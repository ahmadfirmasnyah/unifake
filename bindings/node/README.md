# unifake for Node.js & Bun

Rust-core fake-data generator with guaranteed-unique batches.
Same seed = same output as the Rust, Python, and Go bindings.

```js
import { Faker } from "unifake";

const faker = new Faker(42n, "en_US");
console.log(faker.name("female"));

const batch = faker.uniqueNames("male", 3000); // FN/MN/LN unique + disjoint

// Parallel workers: disjoint shards of the full unique batch
const shard = faker.uniqueNamesShard("female", 0, 4, 42n);

console.log(faker.address()); // { streetAddress, city, ..., fullAddress }
console.log(faker.email(), faker.phoneNumber(), faker.companyName());
console.log(faker.uuid(), faker.iban(), faker.date(), faker.sentence());
```

## Develop

```bash
cd bindings/node
npm install
npm run build        # napi-rs native addon for your platform
npm test             # Node
npm run test:bun     # Bun, same addon via Node-API
```

Release builds ship prebuilt platform packages as npm
`optionalDependencies` (the napi-rs pattern), so users never compile
Rust. See `../../docs/BINDINGS.md`.
