"""unifake: deterministic fake data with guaranteed-unique batches.

>>> from unifake import Faker
>>> faker = Faker(seed=42)
>>> faker.unique_names("male", 3000)  # FN/MN/LN each unique, disjoint
"""

from ._unifake import Faker, __version__

__all__ = ["Faker", "__version__"]
