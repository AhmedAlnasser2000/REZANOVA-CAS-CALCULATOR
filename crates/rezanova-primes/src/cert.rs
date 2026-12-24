// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Primality certificates. A placeholder: the certificate nodes and their checker are not written yet.

use alloc::vec::Vec;

/// A primality certificate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Certificate {
    /// The certificate's proof steps.
    pub nodes: Vec<Node>,
}

/// One proof step. No kind of step exists yet.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {}
