import json
import re
from pathlib import Path

import pytest

from unifake import Faker

VECTORS = json.loads(
    (Path(__file__).resolve().parents[3] / "conformance" / "vectors.json").read_text()
)


def test_module_samples_seed_42_conformance():
    """Fresh Faker(42), calls in conformance.rs order, exact match."""
    samples = VECTORS["module_samples_seed_42"]
    f = Faker(seed=42)
    assert f.address()["full_address"] == samples["address"]
    assert f.email() == samples["email"]
    assert f.username() == samples["username"]
    assert f.phone_number() == samples["phone"]
    assert f.company_name() == samples["company"]
    assert f.job_title() == samples["job_title"]
    assert f.iban() == samples["iban"]
    assert f.credit_card_number() == samples["credit_card"]
    assert f.product_name() == samples["product"]
    assert f.date() == samples["date"]
    assert f.sentence(5) == samples["sentence"]
    assert f.uuid() == samples["uuid"]
    assert f.hex_color() == samples["color"]
    assert f.animal() == samples["animal"]
    assert f.dish() == samples["dish"]


def test_id_id_unique_capacity_3000_both_genders():
    faker = Faker(seed=42, locale="id_ID")
    male = faker.unique_names("male", 3000)
    female = faker.unique_names("female", 3000)
    entries = [
        n[part].lower()
        for n in male + female
        for part in ("first_name", "middle_name", "last_name")
    ]
    assert len(entries) == 18000
    assert len(set(entries)) == 18000


def test_unique_names_shard_disjoint_and_deterministic():
    faker = Faker(seed=999, locale="id_ID")
    shard0 = faker.unique_names_shard("male", 0, 2, seed=42)
    shard1 = faker.unique_names_shard("male", 1, 2, seed=42)
    assert len(shard0) == len(shard1) == 1500
    entries = [
        n[part].lower()
        for n in shard0 + shard1
        for part in ("first_name", "middle_name", "last_name")
    ]
    assert len(set(entries)) == 9000
    # Shard depends only on seed, not on faker state.
    assert Faker(seed=1, locale="id_ID").unique_names_shard(
        "male", 0, 2, seed=42
    ) == shard0
    with pytest.raises(ValueError):
        faker.unique_names_shard("male", 2, 2, seed=42)


def test_formats():
    f = Faker(seed=42)
    assert re.fullmatch(r"[^@]+@example\.(com|org|net)", f.email())
    assert len(f.uuid()) == 36
    assert len(f.ulid()) == 26
    assert len(f.nanoid()) == 21
    assert len(f.nanoid(10)) == 10
    assert len(f.password()) == 16
    assert len(f.iban()) == 22
    assert f.iban().isalnum()
    assert re.fullmatch(r"#[0-9a-f]{6}", f.hex_color())
    assert re.fullmatch(r"\d{4}-\d{2}-\d{2}", f.date())
    assert re.fullmatch(r"\d{4}-\d{2}-\d{2}", f.birthdate(18, 65))
    assert re.fullmatch(r"\d+\.\d+\.\d+\.\d+", f.ipv4())
    assert ":" in f.ipv6()
    assert f.url().startswith("https://")
    assert len(f.isbn13().replace("-", "")) == 13


def test_address_and_country_dicts():
    f = Faker(seed=42, locale="id_ID")
    address = f.address()
    assert set(address) == {
        "street_address",
        "city",
        "state",
        "postal_code",
        "country",
        "country_code",
        "latitude",
        "longitude",
        "full_address",
    }
    assert address["country"] == "Indonesia"
    assert address["country_code"] == "ID"
    assert address["city"] in address["full_address"]
    country = Faker(seed=42).country()
    assert set(country) == {"name", "code", "capital", "currency"}
    assert len(country["code"]) == 2
    assert len(country["currency"]) == 3


def test_all_string_methods_nonempty_and_deterministic():
    methods = [
        "city", "email", "username", "url", "ipv4", "ipv6", "domain_name",
        "password", "phone_number", "company_name", "job_title", "iban",
        "credit_card_number", "currency_code", "amount", "product_name",
        "price", "sku", "isbn13", "date", "birthdate", "sentence",
        "paragraph", "slug", "uuid", "ulid", "nanoid", "hex_color",
        "color_name", "animal", "dish", "vehicle", "sport", "book_title",
        "music_genre", "university_name", "blood_type", "bucket_name",
        "branch_name", "avatar_url", "weather_condition",
    ]
    for method in methods:
        value = getattr(Faker(seed=7), method)()
        assert isinstance(value, str) and value, method
        assert getattr(Faker(seed=7), method)() == value, method


def test_random_primitives():
    f = Faker(seed=42)
    assert 1 <= f.int_range(1, 10) <= 10
    assert 0.0 <= f.float_range(0.0, 1.0) <= 1.0
    assert isinstance(f.boolean(), bool)
    assert f.boolean(1.0) is True
    assert f.boolean(0.0) is False
    numbers = f.lottery_numbers(6, 49)
    assert len(numbers) == 6
    assert len(set(numbers)) == 6
    assert all(1 <= n <= 49 for n in numbers)


def test_generate_dispatch():
    assert Faker(seed=42).generate("email") == Faker(seed=42).email()
    f = Faker(seed=42)
    for field in ("address", "username", "phone", "company", "iban",
                  "product", "date", "uuid", "color", "animal", "dish",
                  "country", "name", "slug", "sentence"):
        assert isinstance(f.generate(field), str) and f.generate(field)
    with pytest.raises(ValueError):
        f.generate("no_such_field")
