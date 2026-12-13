// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Construction-bound modular number-field evidence. New graph envelopes keep
 * the complete original readers and mathematical checks for version one. */
import {demand,type ExecutionContext} from './execution';
import type {ExactField} from './field';
import type {DifferentialBounds} from './differential-field';
import {checkArtifactBounds,inspectExactArtifact} from './artifact-bounds';
import {algebraicSnapshotCodec,verifyAlgebraicSnapshot} from './algebraic-wire';
import {recursiveArtifactGraphWriterWithin,unpackRecursiveArtifactGraph} from './recursive-artifact-graph';
import {encodeStackCodecGraph} from './stack-codec';
import * as w from './decision-wire-algebra';
type Tag='number-field-modular-resultant'|'number-field-polynomial-resultant'|'number-field-polynomial-norm';
export function encodeNumberFieldEvidenceWithin<E,T>(ctx:ExecutionContext,tag:Tag,owner:ExactField<E>,proof:T,codec:w.EvidenceCodec<T>,bounds:DifferentialBounds):unknown{
 checkArtifactBounds(ctx,bounds);const writer=recursiveArtifactGraphWriterWithin(ctx),parts=w.structure(ctx,{construction:algebraicSnapshotCodec(ctx,owner,bounds),evidence:codec});
 const payload=writer.finish(encodeStackCodecGraph(parts,{construction:owner,evidence:proof},writer)),data=Object.freeze({tag,version:2,payload});
 inspectExactArtifact(ctx,bounds,data);return data;
}
export function numberFieldEvidenceBodyWithin<E>(ctx:ExecutionContext,tag:Tag,owner:ExactField<E>,data:unknown,bounds:DifferentialBounds):unknown{
 checkArtifactBounds(ctx,bounds);inspectExactArtifact(ctx,bounds,data);
 const version=data!==null&&typeof data==='object'?Object.getOwnPropertyDescriptor(data,'version'):undefined,graph=version!==undefined&&'value' in version&&version.value===2;
 const raw=w.record(ctx,data,graph?['tag','version','payload']:['tag','version','construction','evidence']);
 demand(raw.tag===tag&&raw.version===(graph?2:1),'invalid-input','number-field artifact tag/version');
 const body=graph?w.record(ctx,unpackRecursiveArtifactGraph(ctx,raw.payload,bounds),['construction','evidence']):raw;
 verifyAlgebraicSnapshot(ctx,owner,body.construction,bounds);return body.evidence;
}
