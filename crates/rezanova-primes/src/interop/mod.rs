// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certificates in other programs' formats (PRIMES2). Imported text is untrusted: an import returns a certificate only
//! after [`check`](fn@crate::check) has accepted it, so nothing here is part of the trust anchor. The conversions are
//! methods of [`Certificate`](crate::Certificate): `to_pari` and `from_pari` for PARI/GP's N − 1 certificates.

mod pari;
