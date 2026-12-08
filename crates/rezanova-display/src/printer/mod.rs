//! Printers (`src/lib/display/printer/`). Only the Equation printer's functions are ported: the response uses them
//! directly, never through the printer adapter (`equationPrinter`), so the adapter is not ported.

pub mod equation;
