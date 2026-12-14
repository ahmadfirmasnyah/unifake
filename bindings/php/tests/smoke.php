<?php

declare(strict_types=1);

use UniFake\Gender;
use UniFake\Library;
use UniFake\NativeException;

// Verify the checkout directly, without installing Composer dependencies.
spl_autoload_register(static function (string $class): void {
    $prefix = 'UniFake\\';
    if (str_starts_with($class, $prefix)) {
        $relative = str_replace('\\', '/', substr($class, strlen($prefix)));
        require dirname(__DIR__) . '/src/' . $relative . '.php';
    }
});

function expectSame(mixed $expected, mixed $actual, string $label): void
{
    if ($expected !== $actual) {
        throw new RuntimeException(
            $label . ' failed: expected ' . var_export($expected, true) . ', got ' . var_export($actual, true),
        );
    }
}

function expectThrows(string $type, callable $operation, string $label): void
{
    try {
        $operation();
    } catch (Throwable $error) {
        if ($error instanceof $type) {
            return;
        }
        throw new RuntimeException($label . ' threw an unexpected error.', 0, $error);
    }
    throw new RuntimeException($label . ' did not throw.');
}

if ($argc !== 2) {
    fwrite(STDERR, "Usage: php -d ffi.enable=1 bindings/php/tests/smoke.php /path/to/libunifake_ffi.so\n");
    exit(2);
}

$vectorPath = dirname(__DIR__, 3) . '/conformance/vectors.json';
$vectors = json_decode((string) file_get_contents($vectorPath), true, 512, JSON_THROW_ON_ERROR);
$lib = Library::load($argv[1]);
$seed = $vectors['seed'];
$locale = $vectors['locale'];

expectSame($vectors['version'], $lib->version(), 'native version');
expectSame($vectors['male_names_first_5'], $lib->batch($seed, 'name_male', 5, $locale), 'names vector');
expectSame(
    $vectors['female_unique_names_first_5'],
    $lib->batch($seed, 'unique_names_female', 5, $locale),
    'unique names vector',
);
expectSame([], $lib->batch($seed, 'name_male', 0), 'empty batch');
expectSame(['#8fc481'], $lib->batch(-1, 'color'), 'unsigned seed bit pattern');

$faker = $lib->faker($seed, $locale);
try {
    foreach ($vectors['module_samples_seed_42'] as $field => $value) {
        $item = $faker->generate($field)[0];
        expectSame($value, $field === 'address' ? $item['full_address'] : $item, $field . ' vector');
    }

    $faker->reseed($seed);
    expectSame($vectors['male_names_first_5'], $faker->generate('name_male', 5), 'reseed');
    expectThrows(LogicException::class, static fn () => serialize($faker), 'serialize');
    expectThrows(Error::class, static fn () => clone $faker, 'clone');

    $other = $lib->faker($seed, $locale);
    try {
        expectSame($vectors['male_names_first_5'], $other->generate('name_male', 5), 'independent handle');
    } finally {
        $other->close();
    }
} finally {
    $faker->close();
}
$faker->close();
expectThrows(LogicException::class, static fn () => $faker->generate('email'), 'closed handle');

$shardA = $lib->uniqueNamesShard($seed, Gender::Female, 0, 2, $locale);
$shardB = $lib->uniqueNamesShard($seed, Gender::Female, 1, 2, $locale);
expectSame(1500, count($shardA), 'shard A capacity');
expectSame(1500, count($shardB), 'shard B capacity');
foreach (['first_name', 'middle_name', 'last_name'] as $column) {
    expectSame([], array_intersect(array_column($shardA, $column), array_column($shardB, $column)), "$column disjointness");
}

expectThrows(NativeException::class, static fn () => $lib->batch($seed, 'not_a_field'), 'invalid field');
expectThrows(NativeException::class, static fn () => $lib->faker($seed, 'zz_ZZ'), 'invalid locale');
expectThrows(NativeException::class, static fn () => $lib->batch($seed, 'unique_names_female', 3001), 'exhausted pool');
expectThrows(InvalidArgumentException::class, static fn () => $lib->batch($seed, 'name_male', -1), 'negative count');
expectThrows(InvalidArgumentException::class, static fn () => $lib->batch($seed, "email\0foo"), 'NUL in field');
expectThrows(
    InvalidArgumentException::class,
    static fn () => $lib->uniqueNamesShard($seed, Gender::Male, 2, 2),
    'invalid shard',
);
expectSame($vectors['male_names_first_5'], $lib->batch($seed, 'name_male', 5), 'recovery after native errors');

fwrite(STDOUT, "UniFake PHP Rust conformance and FFI lifecycle passed.\n");
