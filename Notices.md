# Notices

Sprig's own code is under the license in [LICENSE](LICENSE). This file lists the material in this repository that
comes from elsewhere, under its own terms.

## Lottie Animation Format 1.0.1

- **What:** [conform/lottie/spec/lottie-1.0.1.schema.json](conform/lottie/spec/lottie-1.0.1.schema.json), the JSON
  schema of the Lottie Animation Format specification, version 1.0.1, copied unchanged.
- **By:** the Lottie Animation Community, a working group of the Linux Foundation's Joint Development Foundation.
- **Source:** <https://lottie.github.io/lottie-spec/1.0.1/lottie.schema.json>, from
  <https://github.com/lottie/lottie-spec> at tag 1.0.1.
- **License:** [Community Specification License 1.0](https://github.com/CommunitySpecification/1.0). Sprig
  implements the specification in its Lottie parser (`crates/sprig-paint/src/lottie/spec.rs`) and accepts the
  license's terms, its patent terms included, for that implementation.
- **Use:** a test walks the schema and checks every object type and property it defines against what the parser
  reads. Details are in [conform/lottie/spec/NOTICE](conform/lottie/spec/NOTICE).
