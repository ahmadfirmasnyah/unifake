<?php

declare(strict_types=1);

namespace UniFake;

use LogicException;
use UniFake\Internal\NativeLibrary;

/** A stateful, thread-local UniFake generator. Obtain one via Library::faker(). */
final class Faker
{
    private int $handle = 0;

    /** @internal */
    public function __construct(private readonly NativeLibrary $native, int $seed, ?string $locale)
    {
        $this->handle = $native->open($seed, $locale);
    }

    /** @return list<string|array<string, mixed>> */
    public function generate(string $field, int $count = 1): array
    {
        return $this->native->generate($this->requireOpenHandle(), $field, $count);
    }

    public function reseed(int $seed): void
    {
        $this->native->reseed($this->requireOpenHandle(), $seed);
    }

    /** Close on the creating thread. Safe to call again after success. */
    public function close(): void
    {
        if ($this->handle !== 0) {
            $this->native->close($this->handle);
            $this->handle = 0;
        }
    }

    public function __destruct()
    {
        try {
            $this->close();
        } catch (\Throwable) {
            // Keep destructor cleanup best-effort; call close() to surface errors.
        }
    }

    private function __clone()
    {
        // Cloning would create two owners of the same native handle.
    }

    public function __serialize(): array
    {
        throw new LogicException('A UniFake handle cannot be serialized.');
    }

    public function __unserialize(array $data): void
    {
        throw new LogicException('A UniFake handle cannot be unserialized.');
    }

    private function requireOpenHandle(): int
    {
        if ($this->handle === 0) {
            throw new LogicException('The UniFake handle is closed.');
        }

        return $this->handle;
    }
}
