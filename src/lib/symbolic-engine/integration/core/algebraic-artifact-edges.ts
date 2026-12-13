// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** New Gate B wire edge lists use canonical decimal indices. Mathematical
 * atoms remain separate structured graph nodes; only adjacency storage changes. */
import {demand,type ExecutionContext} from './execution';
import {checkArtifactBounds,inspectExactArtifact,type ExactArtifactBounds} from './artifact-bounds';
import {buildRecursiveArtifactGraphWithin,replayRecursiveArtifactGraphWithin,unpackRecursiveArtifactGraph,recursiveArtifactGraphBlockFormat,
 encodeRecursiveArtifactEdgesWithin as encodeEdges,decodeRecursiveArtifactEdgesWithin as decodeEdges,type RecursiveArtifactNode} from './recursive-artifact-graph';
import * as w from './decision-wire-algebra';
const format='canonical-decimal-edges-v1';
export function packAlgebraicArtifactEdges(ctx:ExecutionContext,input:unknown,bounds:ExactArtifactBounds){
 const graph=buildRecursiveArtifactGraphWithin(ctx,input);
 checkArtifactBounds(ctx,bounds);for(const node of graph.nodes){ctx.tick();const size=node[0]==='atom'?0:node[0]==='list'?node[1].length:node[2].length;if(size+1>bounds.artifactNodes)ctx.exhaust('differential-artifact-nodes');}ctx.allocate(graph.nodes.length+3);
 const nodes=Object.freeze(graph.nodes.map(node=>{ctx.tick();if(node[0]==='atom')return node;if(node[0]==='list')return Object.freeze(['list',encodeEdges(ctx,node[1])]);return Object.freeze(['record',node[1],encodeEdges(ctx,node[2])]);}));
 const data=Object.freeze({format,root:graph.root,nodes});inspectExactArtifact(ctx,bounds,data);return data;
}
export function unpackAlgebraicArtifactEdges(ctx:ExecutionContext,data:unknown,bounds:ExactArtifactBounds):unknown{
 checkArtifactBounds(ctx,bounds);inspectExactArtifact(ctx,bounds,data);
 const discriminator=data!==null&&typeof data==='object'?Object.getOwnPropertyDescriptor(data,'format'):undefined;
 if(discriminator&&'value' in discriminator&&discriminator.value===recursiveArtifactGraphBlockFormat)return unpackRecursiveArtifactGraph(ctx,data,bounds);
 const raw=w.record(ctx,data,['format','root','nodes']);demand(raw.format===format,'invalid-input','artifact edge format');const source=w.array(ctx,raw.nodes);ctx.allocate(source.length+2);
 const nodes:RecursiveArtifactNode[]=source.map((value,index)=>{const node=w.array(ctx,value);if(node[0]==='atom'){demand(node.length===2,'invalid-input','artifact atom coverage');return node as RecursiveArtifactNode;}
  if(node[0]==='list'){demand(node.length===2,'invalid-input','artifact list coverage');return Object.freeze(['list',decodeEdges(ctx,node[1],index,bounds.artifactNodes)]);}
  demand(node[0]==='record'&&node.length===3,'invalid-input','artifact record coverage');const names=w.array(ctx,node[1]);demand(names.every(name=>typeof name==='string'),'invalid-input','artifact record names');return Object.freeze(['record',names as readonly string[],decodeEdges(ctx,node[2],index,bounds.artifactNodes)]);
 });
 // The whole stored artifact has already passed every physical bound. These
 // temporary exact edges are charged and then replayed by the same verifier
 // used by published formats: shape, topology, uniqueness and reachability.
 return replayRecursiveArtifactGraphWithin(ctx,Object.freeze({root:raw.root,nodes:Object.freeze(nodes)}));
}
export {packRecursiveArtifactGraphBlocksWithin as packAlgebraicGraphEdgesWithin} from './recursive-artifact-graph';
