// Package unifake is the Go binding for the unifake fake-data library.
//
// Architecture (see ../../docs/BINDINGS.md): the Rust core is compiled
// to WebAssembly (unifake.wasm, embedded with go:embed; rebuild it
// with build_wasm.sh) and executed with wazero. That keeps `go get`
// and cross-compilation working with CGO disabled, unlike a cgo
// binding.
//
// Determinism: a Faker holds stateful generator state inside its own
// WASM module instance, so a sequence of method calls advances the
// RNG exactly like the Rust core. The same seed and locale produce
// the same sequence as the Rust, Python, and Node/Bun bindings (see
// ../../conformance/vectors.json).
package unifake

import (
	"context"
	_ "embed"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"strings"
	"sync"

	"github.com/tetratelabs/wazero"
	"github.com/tetratelabs/wazero/api"
	"github.com/tetratelabs/wazero/imports/wasi_snapshot_preview1"
)

//go:embed unifake.wasm
var wasmBinary []byte

// ErrClosed is returned by Faker methods called after Close.
var ErrClosed = errors.New("unifake: Faker is closed")

// Gender selects gender-specific name pools.
type Gender int

const (
	Male Gender = iota
	Female
)

func (g Gender) field(prefix string) (string, error) {
	switch g {
	case Male:
		return prefix + "_male", nil
	case Female:
		return prefix + "_female", nil
	default:
		return "", fmt.Errorf("unifake: invalid gender %d (Male or Female)", int(g))
	}
}

func (g Gender) code() (uint64, error) {
	switch g {
	case Male:
		return 0, nil
	case Female:
		return 1, nil
	default:
		return 0, fmt.Errorf("unifake: invalid gender %d (Male or Female)", int(g))
	}
}

// PersonName is one generated person name, split into parts.
type PersonName struct {
	FirstName  string `json:"first_name"`
	MiddleName string `json:"middle_name"`
	LastName   string `json:"last_name"`
}

// FullName returns "First Middle Last".
func (n PersonName) FullName() string {
	return n.FirstName + " " + n.MiddleName + " " + n.LastName
}

// Address is one generated address, split into parts. All parts come
// from the same locale, so the record is internally coherent.
type Address struct {
	StreetAddress string  `json:"street_address"`
	City          string  `json:"city"`
	State         string  `json:"state"` // state (en_US) or province (id_ID)
	PostalCode    string  `json:"postal_code"`
	Country       string  `json:"country"`
	CountryCode   string  `json:"country_code"`
	Latitude      float64 `json:"latitude"`
	Longitude     float64 `json:"longitude"`
	FullAddress   string  `json:"full_address"`
}

// String returns the one-line full address.
func (a Address) String() string { return a.FullAddress }

// The wazero runtime and compiled module are shared by all Fakers
// (compilation happens once, lazily); each Faker gets its own module
// instance, so instances never share generator state. The shared
// runtime lives for the process lifetime.
var (
	sharedOnce     sync.Once
	sharedRuntime  wazero.Runtime
	sharedCompiled wazero.CompiledModule
	sharedErr      error
)

func sharedModule() (wazero.Runtime, wazero.CompiledModule, error) {
	sharedOnce.Do(func() {
		ctx := context.Background()
		sharedRuntime = wazero.NewRuntime(ctx)
		// The wasm32-wasip1 build imports wasi_snapshot_preview1
		// (random_get, clock_time_get, fd_write, ...).
		if _, err := wasi_snapshot_preview1.Instantiate(ctx, sharedRuntime); err != nil {
			sharedErr = fmt.Errorf("unifake: instantiate WASI: %w", err)
			return
		}
		sharedCompiled, sharedErr = sharedRuntime.CompileModule(ctx, wasmBinary)
		if sharedErr != nil {
			sharedErr = fmt.Errorf("unifake: compile embedded WASM: %w", sharedErr)
		}
	})
	return sharedRuntime, sharedCompiled, sharedErr
}

// Faker is a deterministic generator. Same seed and locale = same
// output sequence as the Rust, Python, and Node/Bun bindings.
// Methods are safe for concurrent use (calls are serialized), but
// the generated sequence then depends on call order; use one Faker
// per goroutine for reproducible parallel generation, or
// UniqueNamesShard to partition a unique batch across workers.
type Faker struct {
	mu     sync.Mutex
	seed   uint64
	locale string
	mod    api.Module
	handle uint64
	closed bool
}

// normalizeLocale accepts "en_US"/"en-US"/"id_ID"/"id-ID" in any
// case; "" means en_US. It returns the canonical code.
func normalizeLocale(locale string) (string, error) {
	if locale == "" {
		return "en_US", nil
	}
	parts := strings.SplitN(strings.ReplaceAll(locale, "-", "_"), "_", 2)
	if len(parts) == 2 {
		switch strings.ToLower(parts[0]) + "_" + strings.ToUpper(parts[1]) {
		case "en_US":
			return "en_US", nil
		case "id_ID":
			return "id_ID", nil
		case "de_DE":
			return "de_DE", nil
		case "es_ES":
			return "es_ES", nil
		}
	}
	return "", fmt.Errorf("unifake: unsupported locale %q (supported: en_US, id_ID, de_DE, es_ES)", locale)
}

// New creates a Faker for locale (e.g. "en_US" or "id_ID"; "" means
// "en_US") with the given seed. Call Close when done to release the
// WASM instance.
func New(seed uint64, locale string) (*Faker, error) {
	canonical, err := normalizeLocale(locale)
	if err != nil {
		return nil, err
	}
	runtime, compiled, err := sharedModule()
	if err != nil {
		return nil, err
	}
	ctx := context.Background()
	// Reactor module: run _initialize once at instantiation instead
	// of the default _start (which would exit). WithName("") keeps
	// instances anonymous so many Fakers can coexist.
	config := wazero.NewModuleConfig().
		WithName("").
		WithStartFunctions("_initialize").
		WithStdout(io.Discard).
		WithStderr(io.Discard)
	mod, err := runtime.InstantiateModule(ctx, compiled, config)
	if err != nil {
		return nil, fmt.Errorf("unifake: instantiate WASM module: %w", err)
	}
	f := &Faker{seed: seed, locale: canonical, mod: mod}
	handle, err := f.stateNew(seed, canonical)
	if err != nil {
		_ = mod.Close(ctx)
		return nil, err
	}
	f.handle = handle
	return f, nil
}

// Seed resets the deterministic sequence to seed, keeping the
// locale. It has no effect after Close (later calls return
// ErrClosed).
func (f *Faker) Seed(seed uint64) {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.seed = seed
	if f.closed {
		return
	}
	// Only fails for an unknown handle, which cannot happen before
	// Close; the next generate call would surface any real error.
	_, _ = f.callLocked("unifake_state_seed", f.handle, seed)
}

// Locale returns the faker's canonical locale code, e.g. "en_US".
func (f *Faker) Locale() string { return f.locale }

// Close releases the WASM instance. It is idempotent; methods
// called afterwards return ErrClosed.
func (f *Faker) Close() error {
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.closed {
		return nil
	}
	f.closed = true
	ctx := context.Background()
	_, _ = f.callLocked("unifake_state_free", f.handle)
	return f.mod.Close(ctx)
}

// Version returns the unifake library version, e.g. "0.1.0".
func (f *Faker) Version() (string, error) {
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.closed {
		return "", ErrClosed
	}
	results, err := f.callLocked("unifake_version")
	if err != nil {
		return "", err
	}
	return f.readCString(uint32(results[0]))
}

// Name returns one random person name (parts may repeat across calls).
func (f *Faker) Name(gender Gender) (PersonName, error) {
	field, err := gender.field("name")
	if err != nil {
		return PersonName{}, err
	}
	names, err := f.generateNames(field, 1)
	if err != nil {
		return PersonName{}, err
	}
	return names[0], nil
}

// UniqueNames returns count person names with the uniqueness
// guarantee: first, middle, and last names are each distinct and
// never overlap across columns. It errors instead of repeating
// values when count exceeds pool capacity (3000 per gender for
// en_US and id_ID).
func (f *Faker) UniqueNames(gender Gender, count int) ([]PersonName, error) {
	field, err := gender.field("unique_names")
	if err != nil {
		return nil, err
	}
	if count < 0 {
		return nil, fmt.Errorf("unifake: count must not be negative: %d", count)
	}
	return f.generateNames(field, count)
}

// UniqueNamesShard returns one disjoint shard of the full-capacity
// unique-names batch for seed: the batch is partitioned into
// shardCount contiguous shards and shard shardIndex is returned.
// Shards for the same seed are pairwise disjoint in every column,
// which makes this the parallel-generation API. The result depends
// only on (seed, locale, gender, shardIndex, shardCount) — not on
// this faker's current sequence, which is not advanced.
func (f *Faker) UniqueNamesShard(gender Gender, shardIndex, shardCount int, seed uint64) ([]PersonName, error) {
	code, err := gender.code()
	if err != nil {
		return nil, err
	}
	if shardIndex < 0 || shardCount < 0 {
		return nil, fmt.Errorf("unifake: shard index/count must not be negative: %d of %d", shardIndex, shardCount)
	}
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.closed {
		return nil, ErrClosed
	}
	localePtr, localeLen, err := f.writeCString(f.locale)
	if err != nil {
		return nil, err
	}
	defer f.dealloc(localePtr, localeLen)
	results, err := f.callLocked("unifake_unique_names_shard_json",
		seed, uint64(localePtr), code, uint64(shardIndex), uint64(shardCount))
	if err != nil {
		return nil, err
	}
	return f.takeNamesJSON(uint32(results[0]))
}

// Address returns one generated address record. Address().FullAddress
// is the one-line form used by the conformance vectors.
func (f *Faker) Address() (Address, error) {
	raw, err := f.generateJSON("address", 1)
	if err != nil {
		return Address{}, err
	}
	var addresses []Address
	if err := json.Unmarshal(raw, &addresses); err != nil {
		return Address{}, fmt.Errorf("unifake: decode address: %w", err)
	}
	if len(addresses) != 1 {
		return Address{}, fmt.Errorf("unifake: expected 1 address, got %d", len(addresses))
	}
	return addresses[0], nil
}

// Generate returns one value for a named field, advancing the
// sequence like the equivalent method call. Fields: name_male,
// name_female, unique_names_male, unique_names_female, address,
// email, username, url, ipv4, phone, company, job, iban,
// credit_card, product, price, date, sentence, uuid, color, animal,
// dish, vehicle, sport, city, country (plus aliases phone_number,
// company_name, job_title, credit_card_number, product_name,
// hex_color). Object fields are flattened: address returns the full
// address, name_* returns "First Middle Last". Unknown fields
// return an error.
func (f *Faker) Generate(field string) (string, error) {
	raw, err := f.generateJSON(field, 1)
	if err != nil {
		return "", err
	}
	var elements []json.RawMessage
	if err := json.Unmarshal(raw, &elements); err != nil {
		return "", fmt.Errorf("unifake: decode generate result: %w", err)
	}
	if len(elements) != 1 {
		return "", fmt.Errorf("unifake: expected 1 value for field %q, got %d", field, len(elements))
	}
	element := elements[0]
	if len(element) > 0 && element[0] == '"' {
		var s string
		if err := json.Unmarshal(element, &s); err != nil {
			return "", fmt.Errorf("unifake: decode generate result: %w", err)
		}
		return s, nil
	}
	var object struct {
		FullAddress string `json:"full_address"`
		FirstName   string `json:"first_name"`
		MiddleName  string `json:"middle_name"`
		LastName    string `json:"last_name"`
	}
	if err := json.Unmarshal(element, &object); err == nil {
		if object.FullAddress != "" {
			return object.FullAddress, nil
		}
		if object.FirstName != "" {
			return PersonName{object.FirstName, object.MiddleName, object.LastName}.FullName(), nil
		}
	}
	return string(element), nil
}

// Email returns a random email address, e.g. "solarfalcon@example.org".
func (f *Faker) Email() (string, error) { return f.generateOne("email") }

// Username returns a random username, e.g. "sunnyotter4".
func (f *Faker) Username() (string, error) { return f.generateOne("username") }

// URL returns a random https URL.
func (f *Faker) URL() (string, error) { return f.generateOne("url") }

// IPv4 returns a random IPv4 address.
func (f *Faker) IPv4() (string, error) { return f.generateOne("ipv4") }

// PhoneNumber returns a random phone number for the locale.
func (f *Faker) PhoneNumber() (string, error) { return f.generateOne("phone") }

// CompanyName returns a random company name.
func (f *Faker) CompanyName() (string, error) { return f.generateOne("company") }

// JobTitle returns a random job title.
func (f *Faker) JobTitle() (string, error) { return f.generateOne("job") }

// IBAN returns a random IBAN with a valid checksum.
func (f *Faker) IBAN() (string, error) { return f.generateOne("iban") }

// CreditCardNumber returns a random credit card number (Luhn-valid).
func (f *Faker) CreditCardNumber() (string, error) { return f.generateOne("credit_card") }

// ProductName returns a random product name, e.g. "Sleek Marble Mouse".
func (f *Faker) ProductName() (string, error) { return f.generateOne("product") }

// Price returns a random price with two decimals, in 1.00..1000.00.
func (f *Faker) Price() (string, error) { return f.generateOne("price") }

// Date returns a random ISO date, "YYYY-MM-DD".
func (f *Faker) Date() (string, error) { return f.generateOne("date") }

// Sentence returns a random five-word sentence (the conformance
// vector form).
func (f *Faker) Sentence() (string, error) { return f.generateOne("sentence") }

// UUID returns a random version-4 UUID.
func (f *Faker) UUID() (string, error) { return f.generateOne("uuid") }

// HexColor returns a random hex color, e.g. "#867227".
func (f *Faker) HexColor() (string, error) { return f.generateOne("color") }

// Animal returns a random animal name.
func (f *Faker) Animal() (string, error) { return f.generateOne("animal") }

// Dish returns a random dish name.
func (f *Faker) Dish() (string, error) { return f.generateOne("dish") }

// Vehicle returns a random vehicle description.
func (f *Faker) Vehicle() (string, error) { return f.generateOne("vehicle") }

// Sport returns a random sport name.
func (f *Faker) Sport() (string, error) { return f.generateOne("sport") }

// City returns a random city name for the locale.
func (f *Faker) City() (string, error) { return f.generateOne("city") }

// Country returns a random country name.
func (f *Faker) Country() (string, error) { return f.generateOne("country") }

// --- WASM plumbing. All helpers assume f.mu is held (or the Faker
// is not yet published, in New). ---

func (f *Faker) callLocked(name string, args ...uint64) ([]uint64, error) {
	fn := f.mod.ExportedFunction(name)
	if fn == nil {
		return nil, fmt.Errorf("unifake: embedded WASM is missing export %s (rebuild with build_wasm.sh)", name)
	}
	results, err := fn.Call(context.Background(), args...)
	if err != nil {
		return nil, fmt.Errorf("unifake: call %s: %w", name, err)
	}
	return results, nil
}

// lastError reads unifake_last_error from the guest. The returned
// pointer is guest-owned; it is read, never freed.
func (f *Faker) lastError() string {
	results, err := f.callLocked("unifake_last_error")
	if err != nil || len(results) == 0 || results[0] == 0 {
		return ""
	}
	message, err := f.readCString(uint32(results[0]))
	if err != nil {
		return ""
	}
	return message
}

func (f *Faker) guestError(what string) error {
	if message := f.lastError(); message != "" {
		return fmt.Errorf("unifake: %s: %s", what, message)
	}
	return fmt.Errorf("unifake: %s failed", what)
}

// writeCString copies s plus a NUL terminator into guest memory.
// The caller must dealloc(ptr, length).
func (f *Faker) writeCString(s string) (ptr, length uint32, err error) {
	length = uint32(len(s)) + 1
	results, err := f.callLocked("unifake_alloc", uint64(length))
	if err != nil {
		return 0, 0, err
	}
	ptr = uint32(results[0])
	if ptr == 0 {
		return 0, 0, fmt.Errorf("unifake: guest allocation of %d bytes failed", length)
	}
	if !f.mod.Memory().Write(ptr, append([]byte(s), 0)) {
		f.dealloc(ptr, length)
		return 0, 0, fmt.Errorf("unifake: write %q to guest memory failed", s)
	}
	return ptr, length, nil
}

func (f *Faker) dealloc(ptr, length uint32) {
	_, _ = f.callLocked("unifake_dealloc", uint64(ptr), uint64(length))
}

// readCString reads a NUL-terminated string from guest memory.
func (f *Faker) readCString(ptr uint32) (string, error) {
	memory := f.mod.Memory()
	var buf []byte
	for offset := ptr; ; {
		chunk, ok := memory.Read(offset, 4096)
		if !ok {
			// Near the end of memory the fixed-size read can
			// overrun; retry with exactly what remains.
			if offset >= memory.Size() {
				return "", fmt.Errorf("unifake: guest string at %d is not NUL-terminated", ptr)
			}
			chunk, ok = memory.Read(offset, memory.Size()-offset)
			if !ok {
				return "", fmt.Errorf("unifake: read guest string at %d failed", ptr)
			}
		}
		for i, b := range chunk {
			if b == 0 {
				return string(append(buf, chunk[:i]...)), nil
			}
		}
		buf = append(buf, chunk...)
		offset += uint32(len(chunk))
	}
}

// takeJSONString reads a heap JSON string returned by the guest and
// frees it with unifake_string_free. A NULL pointer becomes an
// error carrying unifake_last_error.
func (f *Faker) takeJSONString(ptr uint32) ([]byte, error) {
	if ptr == 0 {
		return nil, f.guestError("generate")
	}
	jsonText, err := f.readCString(ptr)
	_, _ = f.callLocked("unifake_string_free", uint64(ptr))
	if err != nil {
		return nil, err
	}
	return []byte(jsonText), nil
}

func (f *Faker) takeNamesJSON(ptr uint32) ([]PersonName, error) {
	raw, err := f.takeJSONString(ptr)
	if err != nil {
		return nil, err
	}
	var names []PersonName
	if err := json.Unmarshal(raw, &names); err != nil {
		return nil, fmt.Errorf("unifake: decode names: %w", err)
	}
	return names, nil
}

func (f *Faker) stateNew(seed uint64, locale string) (uint64, error) {
	localePtr, localeLen, err := f.writeCString(locale)
	if err != nil {
		return 0, err
	}
	defer f.dealloc(localePtr, localeLen)
	results, err := f.callLocked("unifake_state_new", seed, uint64(localePtr))
	if err != nil {
		return 0, err
	}
	if results[0] == 0 {
		return 0, f.guestError("create faker")
	}
	return results[0], nil
}

// generateJSON calls unifake_state_generate and returns the raw
// JSON array.
func (f *Faker) generateJSON(field string, count int) ([]byte, error) {
	if count < 0 {
		return nil, fmt.Errorf("unifake: count must not be negative: %d", count)
	}
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.closed {
		return nil, ErrClosed
	}
	fieldPtr, fieldLen, err := f.writeCString(field)
	if err != nil {
		return nil, err
	}
	defer f.dealloc(fieldPtr, fieldLen)
	results, err := f.callLocked("unifake_state_generate",
		f.handle, uint64(fieldPtr), uint64(count))
	if err != nil {
		return nil, err
	}
	return f.takeJSONString(uint32(results[0]))
}

func (f *Faker) generateOne(field string) (string, error) {
	raw, err := f.generateJSON(field, 1)
	if err != nil {
		return "", err
	}
	var values []string
	if err := json.Unmarshal(raw, &values); err != nil {
		return "", fmt.Errorf("unifake: decode %s: %w", field, err)
	}
	if len(values) != 1 {
		return "", fmt.Errorf("unifake: expected 1 %s value, got %d", field, len(values))
	}
	return values[0], nil
}

func (f *Faker) generateNames(field string, count int) ([]PersonName, error) {
	raw, err := f.generateJSON(field, count)
	if err != nil {
		return nil, err
	}
	var names []PersonName
	if err := json.Unmarshal(raw, &names); err != nil {
		return nil, fmt.Errorf("unifake: decode names: %w", err)
	}
	if len(names) != count {
		return nil, fmt.Errorf("unifake: expected %d names, got %d", count, len(names))
	}
	return names, nil
}
