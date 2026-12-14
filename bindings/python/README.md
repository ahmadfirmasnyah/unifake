# unifake for Python

Rust-core fake-data generator with guaranteed-unique batches.
Same seed = same output as the Rust, Node/Bun, and Go bindings.

```python
from unifake import Faker

faker = Faker(seed=42, locale="en_US")
print(faker.name("female"))
# {'first_name': ..., 'middle_name': ..., 'last_name': ..., 'full_name': ...}

batch = faker.unique_names("male", 3000)  # FN/MN/LN unique + disjoint
```

## Develop

```bash
pip install maturin pytest
cd bindings/python
maturin develop
pytest
```

Wheels are abi3 (one wheel per platform, CPython >= 3.9), built by
maturin in CI. See `../../docs/BINDINGS.md`.
