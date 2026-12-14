<?php

declare(strict_types=1);

namespace UniFake\Internal;

use FFI;
use FFI\CData;
use InvalidArgumentException;
use JsonException;
use UniFake\Gender;
use UniFake\NativeException;

/** @internal ABI declarations and ownership belong to this adapter. */
final class NativeLibrary
{
    private const CDEF = <<<'C'
        const char *unifake_version(void);
        const char *unifake_last_error(void);
        char *unifake_generate_json(uint64_t seed, const char *locale, const char *field, size_t count);
        char *unifake_unique_names_shard_json(uint64_t seed, const char *locale, int32_t gender, size_t shard_index, size_t shard_count);
        uint64_t unifake_state_new(uint64_t seed, const char *locale);
        char *unifake_state_generate(uint64_t handle, const char *field, size_t count);
        int32_t unifake_state_seed(uint64_t handle, uint64_t seed);
        int32_t unifake_state_free(uint64_t handle);
        void unifake_string_free(char *ptr);
        C;

    private function __construct(private readonly FFI $ffi)
    {
    }

    public static function load(string $path): self
    {
        if (PHP_INT_SIZE !== 8) {
            throw new NativeException('UniFake requires a 64-bit PHP process.');
        }
        if (!class_exists(FFI::class)) {
            throw new NativeException('Enable the PHP FFI extension before loading UniFake.');
        }

        self::checkCString($path, 'Library path');
        $resolved = realpath($path);
        if ($resolved === false || !is_file($resolved) || !is_readable($resolved)) {
            throw new InvalidArgumentException('Library path must point to a readable UniFake native library.');
        }

        try {
            return new self(FFI::cdef(self::CDEF, $resolved));
        } catch (\FFI\Exception $error) {
            throw new NativeException(
                'Could not load UniFake: check PHP FFI policy and the native library platform and version.',
                0,
                $error,
            );
        }
    }

    public function version(): string
    {
        return self::copyNullableString($this->ffi->unifake_version())
            ?? throw new NativeException('UniFake returned no version.');
    }

    /** @return list<string|array<string, mixed>> */
    public function batch(int $seed, ?string $locale, string $field, int $count): array
    {
        self::checkCString($locale, 'Locale');
        self::checkCString($field, 'Field');
        self::checkCount($count);

        return $this->decodeBatch($this->ffi->unifake_generate_json($seed, $locale, $field, $count));
    }

    /** @return list<array{first_name: string, middle_name: string, last_name: string}> */
    public function shard(int $seed, ?string $locale, Gender $gender, int $index, int $shards): array
    {
        self::checkCString($locale, 'Locale');
        if ($shards <= 0 || $index < 0 || $index >= $shards) {
            throw new InvalidArgumentException('Shard index must be in the range [0, shard count).');
        }

        return $this->decodeBatch(
            $this->ffi->unifake_unique_names_shard_json($seed, $locale, $gender->value, $index, $shards),
        );
    }

    public function open(int $seed, ?string $locale): int
    {
        self::checkCString($locale, 'Locale');
        $handle = $this->ffi->unifake_state_new($seed, $locale);

        return $handle !== 0 ? $handle : throw $this->lastError();
    }

    /** @return list<string|array<string, mixed>> */
    public function generate(int $handle, string $field, int $count): array
    {
        self::checkCString($field, 'Field');
        self::checkCount($count);

        return $this->decodeBatch($this->ffi->unifake_state_generate($handle, $field, $count));
    }

    public function reseed(int $handle, int $seed): void
    {
        if ($this->ffi->unifake_state_seed($handle, $seed) !== 0) {
            throw $this->lastError();
        }
    }

    public function close(int $handle): void
    {
        if ($this->ffi->unifake_state_free($handle) !== 0) {
            throw $this->lastError();
        }
    }

    /** @return list<mixed> */
    private function decodeBatch(?CData $pointer): array
    {
        if ($pointer === null || FFI::isNull($pointer)) {
            throw $this->lastError();
        }

        try {
            $json = FFI::string($pointer);
        } finally {
            $this->ffi->unifake_string_free($pointer);
        }

        try {
            $values = json_decode($json, true, 512, JSON_THROW_ON_ERROR);
        } catch (JsonException $error) {
            throw new NativeException('UniFake returned malformed JSON.', 0, $error);
        }
        if (!str_starts_with($json, '[') || !is_array($values) || !array_is_list($values)) {
            throw new NativeException('UniFake returned a value that is not a JSON array.');
        }

        return $values;
    }

    private function lastError(): NativeException
    {
        $message = self::copyNullableString($this->ffi->unifake_last_error());

        return new NativeException($message ?? 'UniFake native call failed.');
    }

    private static function copyNullableString(CData|string|null $value): ?string
    {
        if (is_string($value)) {
            return $value;
        }

        return $value !== null && !FFI::isNull($value) ? FFI::string($value) : null;
    }

    private static function checkCString(?string $value, string $label): void
    {
        if ($value !== null && str_contains($value, "\0")) {
            throw new InvalidArgumentException($label . ' cannot contain a NUL byte.');
        }
    }

    private static function checkCount(int $count): void
    {
        if ($count < 0) {
            throw new InvalidArgumentException('Count cannot be negative.');
        }
    }
}
