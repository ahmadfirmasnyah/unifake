// Runs under both Node (`node --test`) and Bun (`bun test`)
// after `npm run build` produces the native addon + index.js.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Faker } from "./index.js";

const vectors = JSON.parse(
  readFileSync(new URL("../../conformance/vectors.json", import.meta.url), "utf8"),
);

test("unique names: 18000 entries, all unique", () => {
  const faker = new Faker(42n);
  const male = faker.uniqueNames("male", 3000);
  const female = faker.uniqueNames("female", 3000);
  const entries = [...male, ...female].flatMap((n) => [
    n.firstName.toLowerCase(),
    n.middleName.toLowerCase(),
    n.lastName.toLowerCase(),
  ]);
  assert.equal(entries.length, 18000);
  assert.equal(new Set(entries).size, 18000);
});

test("deterministic seed", () => {
  assert.deepEqual(new Faker(7n).name("female"), new Faker(7n).name("female"));
});

test("conformance: seed 42 module sequence matches vectors.json", () => {
  // Fresh Faker(42), calls in exactly the conformance order
  // (crates/unifake/examples/conformance.rs).
  const f = new Faker(42n);
  const s = vectors.module_samples_seed_42;
  assert.equal(f.address().fullAddress, s.address);
  assert.equal(f.email(), s.email);
  assert.equal(f.username(), s.username);
  assert.equal(f.phoneNumber(), s.phone);
  assert.equal(f.companyName(), s.company);
  assert.equal(f.jobTitle(), s.job_title);
  assert.equal(f.iban(), s.iban);
  assert.equal(f.creditCardNumber(), s.credit_card);
  assert.equal(f.productName(), s.product);
  assert.equal(f.date(), s.date);
  assert.equal(f.sentence(5), s.sentence);
  assert.equal(f.uuid(), s.uuid);
  assert.equal(f.hexColor(), s.color);
  assert.equal(f.animal(), s.animal);
  assert.equal(f.dish(), s.dish);
});

test("conformance: seed 42 name vectors", () => {
  const male = new Faker(42n).uniqueNames("male", 3000);
  // male_names_first_5 is names() (non-unique) in the core; the
  // female vector is unique_names, which we can check directly.
  const female = new Faker(42n).uniqueNames("female", 5);
  assert.deepEqual(
    female.map(({ firstName, middleName, lastName }) => ({
      first_name: firstName,
      middle_name: middleName,
      last_name: lastName,
    })),
    vectors.female_unique_names_first_5,
  );
  assert.equal(male.length, 3000);
});

test("id_ID uniqueNamesShard: shards disjoint and cover capacity", () => {
  const faker = new Faker(0n, "id_ID");
  const shardCount = 4;
  const shards = Array.from({ length: shardCount }, (_, i) =>
    faker.uniqueNamesShard("female", i, shardCount, 99n),
  );
  const entries = shards.flatMap((shard) =>
    shard.flatMap((n) => [
      n.firstName.toLowerCase(),
      n.middleName.toLowerCase(),
      n.lastName.toLowerCase(),
    ]),
  );
  // No entry repeats within or across shards.
  assert.equal(new Set(entries).size, entries.length);
  // Shards partition the full unique batch (id_ID female capacity).
  const total = shards.reduce((sum, shard) => sum + shard.length, 0);
  assert.ok(total > 0);
  assert.equal(total, faker.uniqueNames("female", total).length);
  // Deterministic: same seed/shard gives the same shard again,
  // regardless of the faker's own seed/state.
  assert.deepEqual(
    new Faker(12345n, "id_ID").uniqueNamesShard("female", 1, shardCount, 99n),
    shards[1],
  );
  assert.throws(() => faker.uniqueNamesShard("female", 4, 4, 99n));
  assert.throws(() => faker.uniqueNamesShard("female", 0, 0, 99n));
});

test("formats: internet, finance, commerce, ids", () => {
  const f = new Faker(2024n);
  for (let i = 0; i < 50; i++) {
    assert.match(f.email(), /^[^\s@]+@[^\s@]+\.[^\s@]+$/);
    assert.match(f.username(), /^[a-z0-9._-]+$/i);
    assert.match(f.url(), /^https?:\/\//);
    assert.match(f.domainName(), /^[a-z0-9-]+(\.[a-z0-9-]+)+$/i);
    const ip = f.ipv4().split(".");
    assert.equal(ip.length, 4);
    for (const octet of ip) {
      assert.match(octet, /^\d{1,3}$/);
      assert.ok(Number(octet) <= 255);
    }
    assert.match(f.ipv6(), /^[0-9a-f:]+$/i);
    assert.match(f.iban(), /^DE\d{20}$/);
    assert.match(f.creditCardNumber(), /^\d{15,16}$/);
    assert.match(f.currencyCode(), /^[A-Z]{3}$/);
    assert.match(f.amount(100, 10000), /^\d+\.\d{2}$/);
    assert.match(f.price(100, 10000), /^\d+\.\d{2}$/);
    assert.match(f.sku(), /^[A-Z0-9]+(-[A-Z0-9]+)+$/);
    assert.match(f.isbn13(), /^97[89]\d{10}$/);
    assert.match(f.uuid(), /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/);
    assert.match(f.ulid(), /^[0-7][0-9A-HJKMNP-TV-Z]{25}$/);
    assert.match(f.nanoid(), /^[A-Za-z0-9_-]{21}$/);
    assert.match(f.nanoid(8), /^[A-Za-z0-9_-]{8}$/);
    assert.match(f.hexColor(), /^#[0-9a-f]{6}$/i);
    assert.match(f.slug(), /^[a-z0-9]+(-[a-z0-9]+)*$/);
    assert.equal(f.slug(4).split("-").length, 4);
    assert.match(f.avatarUrl(), /^https:\/\/example\.com\/avatar\/\d+\.png$/);
    assert.match(f.bucketName(), /^[a-z0-9]+(-[a-z0-9]+)*$/);
    assert.match(f.branchName(), /^[a-z]+\/[a-z0-9-]+$/);
    assert.match(f.bloodType(), /^(A|B|AB|O)[+-]$/);
    assert.equal(f.password().length, 16);
    assert.equal(f.password(24).length, 24);
  }
});

test("formats: dates, text, address object, misc strings", () => {
  const f = new Faker(7n);
  for (let i = 0; i < 50; i++) {
    assert.match(f.date(), /^\d{4}-\d{2}-\d{2}$/);
    const birth = f.birthdate(18, 65);
    assert.match(birth, /^\d{4}-\d{2}-\d{2}$/);
    const age = 2026 - Number(birth.slice(0, 4));
    assert.ok(age >= 18 && age <= 65, `age ${age}`);
    const sentence = f.sentence();
    assert.ok(sentence.endsWith("."));
    assert.equal(f.sentence(5).replace(/\.$/, "").split(" ").length, 5);
    assert.ok(f.paragraph().length > 0);
    const address = f.address();
    assert.ok(address.streetAddress.length > 0);
    assert.ok(address.city.length > 0);
    assert.match(address.postalCode, /^\d{5}$/);
    assert.equal(address.countryCode, "US");
    assert.ok(address.latitude >= 24 && address.latitude <= 50);
    assert.ok(address.longitude >= -125 && address.longitude <= -66);
    assert.equal(
      address.fullAddress,
      `${address.streetAddress}, ${address.city}, ${address.state} ${address.postalCode}, ${address.country}`,
    );
    for (const value of [
      f.city(), f.phoneNumber(), f.companyName(), f.jobTitle(),
      f.productName(), f.colorName(), f.animal(), f.dish(), f.vehicle(),
      f.sport(), f.bookTitle(), f.musicGenre(), f.universityName(),
      f.weatherCondition(),
    ]) {
      assert.equal(typeof value, "string");
      assert.ok(value.length > 0);
    }
  }
});

test("random helpers respect ranges", () => {
  const f = new Faker(3n);
  for (let i = 0; i < 200; i++) {
    const n = f.intRange(5, 10);
    assert.ok(Number.isInteger(n) && n >= 5 && n <= 10);
    const x = f.floatRange(1.5, 2.5);
    assert.ok(x >= 1.5 && x < 2.5);
    assert.equal(typeof f.boolean(), "boolean");
  }
  assert.equal(new Faker(3n).boolean(0), false);
  assert.equal(new Faker(3n).boolean(1), true);
});

test("id_ID locale smoke", () => {
  const f = new Faker(42n, "id_ID");
  const address = f.address();
  assert.equal(address.country, "Indonesia");
  assert.equal(address.countryCode, "ID");
  assert.ok(f.name("male").fullName.length > 0);
});
