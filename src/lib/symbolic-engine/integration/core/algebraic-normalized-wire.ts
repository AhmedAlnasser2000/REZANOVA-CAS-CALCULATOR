// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Explicit normalized native values for new formats. Legacy codecs are intact. */
import type {ExactField} from './field';
import type {RationalFunctionField} from './rational-function';
import {AlgebraicDivisorWireContext} from './algebraic-divisor-wire-context';
import type {CurveConstant} from './algebraic-curve-coordinates';
import {algebraicNormalizedValueCodec} from './algebraic-normalized-value';
export {algebraicNormalizedValueCodec} from './algebraic-normalized-value';
/** Only the new format opts into these explicit normalization records. The
 * context remains operation-local and exact-owner-bound; references are data. */
export class NormalizedAlgebraicWireContext extends AlgebraicDivisorWireContext {
  override native<E>(field: ExactField<E>) {return this.memo('normalized-native', field, algebraicNormalizedValueCodec(this.ctx, field, this.bounds));}
  override coefficient(field: RationalFunctionField<CurveConstant>) {return this.native(field.ring.domain);}
  override scalar(field: RationalFunctionField<CurveConstant>) {return this.native(field);}
}
