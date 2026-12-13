// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {it,expect} from 'vitest';
import {fresh,bounds} from './__tests__/algebraic-support';
import {packAlgebraicArtifactEdges,packAlgebraicGraphEdgesWithin,unpackAlgebraicArtifactEdges} from './algebraic-artifact-edges';
import {buildRecursiveArtifactGraphWithin} from './recursive-artifact-graph';
it('rejects noncanonical, forward and missing decimal references',()=>{const data=packAlgebraicArtifactEdges(fresh(),{a:['0','1']},bounds);for(const value of ['00','+0',' 0','0,','0,,1',String(data.root)]){const copy=structuredClone(data)as unknown as{root:number;nodes:unknown[][]};copy.nodes[copy.root]=['record',['a'],value];expect(()=>unpackAlgebraicArtifactEdges(fresh(),copy,bounds)).toThrow(/invalid-input/);}});
it('bounds expanded adjacency in addition to the whole stored artifact',()=>{const data={format:'canonical-decimal-edges-v1',root:1,nodes:[['atom',null],['list',Array(bounds.artifactNodes).fill('0').join(',')]]},ctx=fresh();expect(()=>unpackAlgebraicArtifactEdges(ctx,data,bounds)).toThrow(/resource-limit.*artifact-nodes/);expect(()=>ctx.tick()).toThrow(/resource-limit/);expect(()=>packAlgebraicArtifactEdges(fresh(),Array(bounds.artifactNodes).fill(null),bounds)).toThrow(/resource-limit.*artifact-nodes/);});
it('retains every exact leaf and rejects oversized mathematical nodes',()=>{const input=Array.from({length:20000},(_,i)=>String(i)),data=packAlgebraicArtifactEdges(fresh(),input,bounds);expect(unpackAlgebraicArtifactEdges(fresh(),data,bounds)).toEqual(input);expect(()=>packAlgebraicArtifactEdges(fresh(),Array.from({length:40000},(_,i)=>String(i)),bounds)).toThrow(/resource-limit/);});
it('replays flat graph blocks with the same exact logical graph and physical bounds',()=>{
 const ctx=fresh(),input=Object.freeze({first:Object.freeze({a:'1'}),second:[true,null,7]}),graph=buildRecursiveArtifactGraphWithin(ctx,input);
 const data=packAlgebraicGraphEdgesWithin(ctx,graph,bounds);expect(unpackAlgebraicArtifactEdges(fresh(),data,bounds)).toEqual(input);
 for(const patch of [{artifactNodes:1},{artifactBytes:1},{artifactDepth:1}])expect(()=>unpackAlgebraicArtifactEdges(fresh(),data,{...bounds,...patch})).toThrow('resource-limit');
});
it.each(['atom-order','unused-atom','unused-schema','forward','cycle','zero-prefix','duplicate','root','flag','atom-type'])('rejects altered graph blocks: %s',kind=>{
 const ctx=fresh(),data=structuredClone(packAlgebraicGraphEdgesWithin(ctx,buildRecursiveArtifactGraphWithin(ctx,{child:{a:'1'}}),bounds)) as {root:number;atoms:unknown[];records:string[][];nodes:string[];trusted?:boolean};
 if(kind==='atom-order')data.nodes[0]='a:1';if(kind==='unused-atom')data.atoms.push(false);if(kind==='unused-schema')data.records.push(['unused']);
 if(kind==='forward')data.nodes[data.root]=`r:1:${data.root+1}`;if(kind==='cycle')data.nodes[data.root]=`r:1:${data.root}`;
 if(kind==='zero-prefix')data.nodes[0]='a:00';if(kind==='duplicate')data.nodes.splice(1,0,'a:0');if(kind==='root')data.root--;
 if(kind==='flag')data.trusted=true;if(kind==='atom-type')data.atoms[0]={trusted:true};
 expect(()=>unpackAlgebraicArtifactEdges(fresh(),data,bounds)).toThrow('invalid-input');
});
