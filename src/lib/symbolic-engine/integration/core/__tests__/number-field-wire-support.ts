// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {ExecutionContext} from '../execution';
import type {DifferentialBounds} from '../differential-field';
import {unpackRecursiveArtifactGraph} from '../recursive-artifact-graph';
/** Original-reader mutation fixtures. This does not weaken a production codec
 * or change a published mathematical record. New graph attacks are separate. */
export function originalNumberFieldArtifact(ctx:ExecutionContext,data:unknown,bounds:DifferentialBounds){
 const wire=data as {tag:string;version:number;payload:unknown};
 if(wire.version!==2)throw Error('expected new number-field graph fixture');
 const body=unpackRecursiveArtifactGraph(ctx,wire.payload,bounds) as {construction:unknown;evidence:unknown};
 return JSON.parse(JSON.stringify({tag:wire.tag,version:1,...body}));
}
