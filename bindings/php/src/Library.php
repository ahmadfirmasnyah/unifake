<?php

declare(strict_types=1);

namespace UniFake;

use UniFake\Internal\NativeLibrary;

/** The UniFake library loaded from a trusted, platform-matching native binary. */
final class Library
{
    private function __construct(private readonly NativeLibrary $native)
    {
    }

    public static function load(string $path): self
    {
        return new self(NativeLibrary::load($path));
    }

    public function version(): string
    {
        return $this->native->version();
    }

    public function faker(int $seed, ?string $locale = null): Faker
    {
        return new Faker($this->native, $seed, $locale);
    }

    /** @return list<string|array<string, mixed>> */
    public function batch(int $seed, string $field, int $count = 1, ?string $locale = null): array
    {
        return $this->native->batch($seed, $locale, $field, $count);
    }

    /** @return list<array{first_name: string, middle_name: string, last_name: string}> */
    public function uniqueNamesShard(
        int $seed,
        Gender $gender,
        int $shardIndex,
        int $shardCount,
        ?string $locale = null,
    ): array {
        return $this->native->shard($seed, $locale, $gender, $shardIndex, $shardCount);
    }
}
