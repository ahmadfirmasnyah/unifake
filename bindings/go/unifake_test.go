package unifake_test

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"github.com/ahmadfirmasnyah/unifake/bindings/go"
)

type vectors struct {
	MaleNamesFirst5         []unifake.PersonName `json:"male_names_first_5"`
	FemaleUniqueNamesFirst5 []unifake.PersonName `json:"female_unique_names_first_5"`
	ModuleSamplesSeed42     map[string]string    `json:"module_samples_seed_42"`
}

func loadVectors(t *testing.T) vectors {
	t.Helper()
	raw, err := os.ReadFile(filepath.Join("..", "..", "conformance", "vectors.json"))
	if err != nil {
		t.Fatalf("read conformance vectors: %v", err)
	}
	var v vectors
	if err := json.Unmarshal(raw, &v); err != nil {
		t.Fatalf("decode conformance vectors: %v", err)
	}
	return v
}

func mustNew(t *testing.T, seed uint64, locale string) *unifake.Faker {
	t.Helper()
	f, err := unifake.New(seed, locale)
	if err != nil {
		t.Fatalf("New(%d, %q): %v", seed, locale, err)
	}
	t.Cleanup(func() { _ = f.Close() })
	return f
}

// mustString(t)(f.Email()) unwraps a (string, error) generator call.
func mustString(t *testing.T) func(string, error) string {
	t.Helper()
	return func(value string, err error) string {
		t.Helper()
		if err != nil {
			t.Fatalf("generate: %v", err)
		}
		if value == "" {
			t.Fatal("generated empty string")
		}
		return value
	}
}

// TestConformanceModuleSamplesSeed42 is the cross-language contract:
// fresh Faker(42), calls in conformance.rs order, exact match.
func TestConformanceModuleSamplesSeed42(t *testing.T) {
	samples := loadVectors(t).ModuleSamplesSeed42
	f := mustNew(t, 42, "en_US")

	address, err := f.Address()
	if err != nil {
		t.Fatalf("Address: %v", err)
	}
	steps := []struct {
		key   string
		value string
	}{
		{"address", address.FullAddress},
		{"email", mustString(t)(f.Email())},
		{"username", mustString(t)(f.Username())},
		{"phone", mustString(t)(f.PhoneNumber())},
		{"company", mustString(t)(f.CompanyName())},
		{"job_title", mustString(t)(f.JobTitle())},
		{"iban", mustString(t)(f.IBAN())},
		{"credit_card", mustString(t)(f.CreditCardNumber())},
		{"product", mustString(t)(f.ProductName())},
		{"date", mustString(t)(f.Date())},
		{"sentence", mustString(t)(f.Sentence())},
		{"uuid", mustString(t)(f.UUID())},
		{"color", mustString(t)(f.HexColor())},
		{"animal", mustString(t)(f.Animal())},
		{"dish", mustString(t)(f.Dish())},
	}
	for _, step := range steps {
		if step.value != samples[step.key] {
			t.Errorf("%s = %q, want conformance vector %q", step.key, step.value, samples[step.key])
		}
	}
}

func TestConformanceMaleNamesSeed42(t *testing.T) {
	want := loadVectors(t).MaleNamesFirst5
	f := mustNew(t, 42, "en_US")
	for i, expected := range want {
		name, err := f.Name(unifake.Male)
		if err != nil {
			t.Fatalf("Name: %v", err)
		}
		if name != expected {
			t.Errorf("male name %d = %+v, want %+v", i, name, expected)
		}
	}
}

func TestConformanceFemaleUniqueNamesSeed42(t *testing.T) {
	want := loadVectors(t).FemaleUniqueNamesFirst5
	f := mustNew(t, 42, "en_US")
	names, err := f.UniqueNames(unifake.Female, 5)
	if err != nil {
		t.Fatalf("UniqueNames: %v", err)
	}
	if len(names) != len(want) {
		t.Fatalf("got %d names, want %d", len(names), len(want))
	}
	for i := range want {
		if names[i] != want[i] {
			t.Errorf("female unique name %d = %+v, want %+v", i, names[i], want[i])
		}
	}
}

func nameEntries(names []unifake.PersonName) []string {
	entries := make([]string, 0, len(names)*3)
	for _, n := range names {
		entries = append(entries,
			strings.ToLower(n.FirstName),
			strings.ToLower(n.MiddleName),
			strings.ToLower(n.LastName))
	}
	return entries
}

func assertAllUnique(t *testing.T, entries []string) {
	t.Helper()
	seen := make(map[string]bool, len(entries))
	for _, entry := range entries {
		if seen[entry] {
			t.Fatalf("duplicate name entry %q", entry)
		}
		seen[entry] = true
	}
}

func TestUniqueNamesDisjoint100(t *testing.T) {
	f := mustNew(t, 42, "en_US")
	male, err := f.UniqueNames(unifake.Male, 100)
	if err != nil {
		t.Fatalf("UniqueNames male: %v", err)
	}
	female, err := f.UniqueNames(unifake.Female, 100)
	if err != nil {
		t.Fatalf("UniqueNames female: %v", err)
	}
	if len(male) != 100 || len(female) != 100 {
		t.Fatalf("got %d male, %d female; want 100 each", len(male), len(female))
	}
	// 600 entries, unique across columns and genders.
	entries := append(nameEntries(male), nameEntries(female)...)
	if len(entries) != 600 {
		t.Fatalf("got %d entries, want 600", len(entries))
	}
	assertAllUnique(t, entries)

	// Over capacity errors instead of repeating values.
	if _, err := f.UniqueNames(unifake.Male, 3001); err == nil {
		t.Fatal("UniqueNames(3001) should exceed en_US capacity 3000")
	}
	if _, err := f.UniqueNames(unifake.Male, -1); err == nil {
		t.Fatal("UniqueNames(-1) should error")
	}
}

func TestUniqueNamesShardIDIDDisjoint(t *testing.T) {
	f := mustNew(t, 999, "id_ID")
	shard0, err := f.UniqueNamesShard(unifake.Male, 0, 2, 42)
	if err != nil {
		t.Fatalf("shard 0: %v", err)
	}
	shard1, err := f.UniqueNamesShard(unifake.Male, 1, 2, 42)
	if err != nil {
		t.Fatalf("shard 1: %v", err)
	}
	if len(shard0) != 1500 || len(shard1) != 1500 {
		t.Fatalf("shard sizes %d, %d; want 1500 each (id_ID capacity 3000)", len(shard0), len(shard1))
	}
	entries := append(nameEntries(shard0), nameEntries(shard1)...)
	if len(entries) != 9000 {
		t.Fatalf("got %d entries, want 9000", len(entries))
	}
	assertAllUnique(t, entries)

	// Shard depends only on seed, not on faker state or seed.
	other := mustNew(t, 1, "id_ID")
	again, err := other.UniqueNamesShard(unifake.Male, 0, 2, 42)
	if err != nil {
		t.Fatalf("shard again: %v", err)
	}
	for i := range shard0 {
		if again[i] != shard0[i] {
			t.Fatalf("shard not deterministic at %d: %+v vs %+v", i, again[i], shard0[i])
		}
	}
	if _, err := f.UniqueNamesShard(unifake.Male, 2, 2, 42); err == nil {
		t.Fatal("shard 2 of 2 should error")
	}
	if _, err := f.UniqueNamesShard(unifake.Male, 0, 0, 42); err == nil {
		t.Fatal("shard count 0 should error")
	}
}

func TestFormats(t *testing.T) {
	f := mustNew(t, 42, "en_US")
	checks := []struct {
		name    string
		pattern string
		value   string
	}{
		{"email", `^[^@]+@example\.(com|org|net)$`, mustString(t)(f.Email())},
		{"uuid", `^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$`, mustString(t)(f.UUID())},
		{"iban", `^[A-Z]{2}[0-9]{20}$`, mustString(t)(f.IBAN())},
		{"hex_color", `^#[0-9a-f]{6}$`, mustString(t)(f.HexColor())},
		{"date", `^\d{4}-\d{2}-\d{2}$`, mustString(t)(f.Date())},
		{"ipv4", `^\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}$`, mustString(t)(f.IPv4())},
		{"url", `^https://`, mustString(t)(f.URL())},
		{"credit_card", `^\d{13,19}$`, mustString(t)(f.CreditCardNumber())},
		{"price", `^\d+\.\d{2}$`, mustString(t)(f.Price())},
		{"sentence", `\.$`, mustString(t)(f.Sentence())},
	}
	for _, check := range checks {
		if !regexp.MustCompile(check.pattern).MatchString(check.value) {
			t.Errorf("%s = %q, want match %s", check.name, check.value, check.pattern)
		}
	}
	for _, value := range []string{
		mustString(t)(f.Username()),
		mustString(t)(f.PhoneNumber()),
		mustString(t)(f.CompanyName()),
		mustString(t)(f.JobTitle()),
		mustString(t)(f.ProductName()),
		mustString(t)(f.Animal()),
		mustString(t)(f.Dish()),
		mustString(t)(f.Vehicle()),
		mustString(t)(f.Sport()),
		mustString(t)(f.City()),
		mustString(t)(f.Country()),
	} {
		_ = value // non-empty already asserted by mustString
	}
}

func TestGenerateDispatch(t *testing.T) {
	// Generate advances the same sequence as the named method.
	viaGenerate := mustString(t)(mustNew(t, 42, "en_US").Generate("email"))
	viaMethod := mustString(t)(mustNew(t, 42, "en_US").Email())
	if viaGenerate != viaMethod {
		t.Errorf("Generate(email) = %q, Email() = %q", viaGenerate, viaMethod)
	}

	f := mustNew(t, 42, "en_US")
	for _, field := range []string{
		"name_male", "name_female", "unique_names_male", "unique_names_female",
		"address", "email", "username", "url", "ipv4", "phone", "company",
		"job", "iban", "credit_card", "product", "price", "date", "sentence",
		"uuid", "color", "animal", "dish", "vehicle", "sport", "city", "country",
	} {
		if value := mustString(t)(f.Generate(field)); value == "" {
			t.Errorf("Generate(%q) returned empty", field)
		}
	}
	if _, err := f.Generate("no_such_field"); err == nil {
		t.Fatal("Generate(no_such_field) should error")
	} else if !strings.Contains(err.Error(), "unknown field") {
		t.Errorf("Generate error should name the problem, got: %v", err)
	}

	// Object fields flatten to a readable string.
	address := mustString(t)(mustNew(t, 42, "en_US").Generate("address"))
	if !strings.Contains(address, ",") {
		t.Errorf("Generate(address) = %q, want full address", address)
	}
	name := mustString(t)(mustNew(t, 42, "en_US").Generate("name_male"))
	if len(strings.Fields(name)) != 3 {
		t.Errorf("Generate(name_male) = %q, want three parts", name)
	}
}

func TestSeedResetLocaleAndIDID(t *testing.T) {
	if _, err := unifake.New(42, "xx_XX"); err == nil {
		t.Fatal("New with unsupported locale should error")
	}
	// Locale spellings normalize like the Rust core.
	for _, locale := range []string{"", "en_US", "en-US", "EN-us"} {
		f := mustNew(t, 42, locale)
		if f.Locale() != "en_US" {
			t.Errorf("New(42, %q).Locale() = %q, want en_US", locale, f.Locale())
		}
	}

	f := mustNew(t, 42, "en_US")
	first := mustString(t)(f.Email())
	_ = mustString(t)(f.Email())
	f.Seed(42)
	if again := mustString(t)(f.Email()); again != first {
		t.Errorf("after Seed(42), Email() = %q, want %q", again, first)
	}

	id := mustNew(t, 42, "id-ID")
	if id.Locale() != "id_ID" {
		t.Errorf("Locale() = %q, want id_ID", id.Locale())
	}
	address, err := id.Address()
	if err != nil {
		t.Fatalf("id_ID Address: %v", err)
	}
	if address.Country != "Indonesia" || address.CountryCode != "ID" {
		t.Errorf("id_ID address country = %q/%q, want Indonesia/ID", address.Country, address.CountryCode)
	}
	if !strings.Contains(address.FullAddress, address.City) {
		t.Errorf("full address %q should contain city %q", address.FullAddress, address.City)
	}
	name, err := id.Name(unifake.Female)
	if err != nil {
		t.Fatalf("id_ID Name: %v", err)
	}
	if name.FullName() == "" || len(strings.Fields(name.FullName())) != 3 {
		t.Errorf("id_ID name = %q", name.FullName())
	}
}

func TestIndependentFakersAndClose(t *testing.T) {
	a := mustNew(t, 42, "en_US")
	b := mustNew(t, 42, "en_US")
	// Interleaved calls on separate instances stay in lockstep.
	for i := 0; i < 5; i++ {
		if va, vb := mustString(t)(a.Email()), mustString(t)(b.Email()); va != vb {
			t.Fatalf("instance divergence at %d: %q vs %q", i, va, vb)
		}
	}
	if version := mustString(t)(a.Version()); len(strings.Split(version, ".")) != 3 {
		t.Errorf("Version() = %q, want semver", version)
	}

	if err := a.Close(); err != nil {
		t.Fatalf("Close: %v", err)
	}
	if err := a.Close(); err != nil {
		t.Fatalf("second Close should be a no-op: %v", err)
	}
	if _, err := a.Email(); !errors.Is(err, unifake.ErrClosed) {
		t.Errorf("Email after Close error = %v, want ErrClosed", err)
	}
	// Closing one instance does not affect another.
	_ = mustString(t)(b.Email())
}
