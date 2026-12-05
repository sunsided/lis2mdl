# STMicroelectronics LIS2MDL Magnetometer Registers

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Coverage][codecov-image]][codecov-link]
[![Safety Dance][safety-image]][safety-link]
![MSRV][msrv-image]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

> A typed map of the LIS2MDL's I²C/SPI-accessible registers.

Provides functions and named fields to read and modify the magnetometer registers,
built on [`hardware-registers`](https://crates.io/crates/hardware-registers).
The register map follows the LIS2MDL datasheet (DS12144 Rev 6).

See also the [`lis2mdl`](https://crates.io/crates/lis2mdl) driver.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/lis2mdl/blob/main/lis2mdl-registers/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/lis2mdl/blob/main/lis2mdl-registers/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/lis2mdl/blob/main/lis2mdl-registers/LICENSE-MIT) or http://opensource.org/licenses/MIT)

[crates-image]: https://img.shields.io/crates/v/lis2mdl-registers
[crates-link]: https://crates.io/crates/lis2mdl-registers
[docs-image]: https://docs.rs/lis2mdl-registers/badge.svg
[docs-link]: https://docs.rs/lis2mdl-registers/
[build-image]: https://github.com/sunsided/lis2mdl/actions/workflows/ci.yml/badge.svg
[build-link]: https://github.com/sunsided/lis2mdl/actions
[codecov-image]: https://codecov.io/gh/sunsided/lis2mdl/graph/badge.svg
[codecov-link]: https://codecov.io/gh/sunsided/lis2mdl
[safety-image]: https://img.shields.io/badge/unsafe-forbidden-success.svg
[safety-link]: https://github.com/rust-secure-code/safety-dance/
[msrv-image]: https://img.shields.io/badge/rustc-1.85+-blue.svg
[license-eupl-image]: https://img.shields.io/badge/license-EUPL_1.2-blue.svg
[license-eupl-link]: https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12
[license-apache-image]: https://img.shields.io/badge/license-Apache_2.0-blue.svg
[license-apache-link]: https://www.apache.org/licenses/LICENSE-2.0
[license-mit-image]: https://img.shields.io/badge/license-MIT-blue.svg
[license-mit-link]: https://opensource.org/licenses/MIT
