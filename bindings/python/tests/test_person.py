import pytest

from unifake import Faker


def test_unique_names_full_capacity():
    faker = Faker(seed=42)
    male = faker.unique_names("male", 3000)
    female = faker.unique_names("female", 3000)
    entries = [
        n[part].lower()
        for n in male + female
        for part in ("first_name", "middle_name", "last_name")
    ]
    assert len(entries) == 18000
    assert len(set(entries)) == 18000


def test_deterministic_seed():
    assert Faker(seed=7).name("female") == Faker(seed=7).name("female")


def test_pool_exhausted():
    with pytest.raises(ValueError):
        Faker(seed=1).unique_names("male", 3001)
