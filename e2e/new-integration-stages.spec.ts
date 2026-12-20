// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {test,expect} from '@playwright/test';
import {installClipboardCapture,openWorkspaceFromMenu,setMathFieldLatex} from './helpers';

// Real computation in Rust's module (Integration PORT4 G1: the shared loader's engine worker); only delivery of the
// checked answer (the worker's `done` reply, after the early answer) is held. Rust writes the saved file with the
// checked answer, so it is ready when the answer is.
test('Integration shows unchecked output, Verified with its saved file, and honest stopped/failed states',async({page},info)=>{
  await page.addInitScript(()=>{
    const state={mode:'hold',checked:undefined as undefined|(()=>void),release:undefined as unknown as (kind:'checked')=>void,failed:false,exhausted:false};
    (window as unknown as {integrationStageTest:typeof state}).integrationStageTest=state;
    state.release=kind=>{const run=state[kind];state[kind]=undefined;run?.();};
    const NativeWorker=window.Worker;
    window.Worker=class extends NativeWorker{
      private callback: Worker['onmessage']=null;
      private engine:boolean;
      constructor(url:string|URL,options?:WorkerOptions){super(url,options);this.engine=String(url).includes('engine.worker');
        super.addEventListener('message',event=>{
          const send=(data:unknown=event.data)=>this.callback?.call(this,data===event.data?event:new MessageEvent('message',{data}));
          if(this.engine && event.data.type==='done' && event.data.outcome?.kind==='answer' && state.mode==='hold'){
            state.checked=()=>{
              if(state.failed||state.exhausted){
                const answer=JSON.parse(event.data.outcome.text);
                const response={document:{version:7,outcomeKind:'error',title:state.failed?'Verification failed':'Execution limit reached',
                  error:'Controlled checking interruption',warnings:[]},request:answer.request,usage:answer.usage,checks:[],failedStage:'verify',
                  ...(state.exhausted?{stop:'work'}:{})};
                send({type:'done',outcome:{kind:'answer',status:0,text:JSON.stringify(response)}});
              } else send();
            };
          } else send();
        });
      }
      override get onmessage(){return this.callback;}
      override set onmessage(value:Worker['onmessage']){this.callback=value;}
    };
  });
  await installClipboardCapture(page);await page.goto('/');await openWorkspaceFromMenu(page, 'New Integration');
  const workspace=page.getByTestId('new-integration-page'),result=workspace.getByTestId('integration-result');
  const begin=async(input:string)=>{await setMathFieldLatex(page,input,'new-integration-editor');await workspace.getByRole('button',{name:'Integrate',exact:true}).click();await expect(result).toHaveAttribute('data-checked','no',{timeout:30000});};
  const release=async(kind:'checked')=>page.evaluate(k=>(window as unknown as {integrationStageTest:{release:(k:'checked')=>void}}).integrationStageTest.release(k),kind);
  await begin('\\int \\frac{1}{x^2+1}\\,dx');
  await expect(workspace.getByTestId('integration-unchecked')).toHaveText('Not checked yet');
  await expect(workspace.getByRole('button',{name:'Export derivation'})).toBeDisabled();
  await workspace.getByText('Conditions',{exact:true}).click();await workspace.getByText('Original condition entries',{exact:true}).click();
  await page.screenshot({path:info.outputPath('candidate-conditions.png'),fullPage:true});
  await workspace.getByRole('button',{name:'Copy LaTeX'}).click();await expect(workspace.getByRole('status').filter({hasText:'Copied'})).toContainText('not checked');
  const copied=await page.evaluate(()=>window.__calcwizClipboardText);expect(copied).toContain('\\sum_');expect(copied).toContain('C');expect(copied).not.toContain('checked');
  await workspace.getByRole('button',{name:'Show full formula'}).click();expect(await workspace.evaluate(e=>e.scrollWidth<=e.clientWidth+2)).toBe(true);
  await page.screenshot({path:info.outputPath('candidate-full.png'),fullPage:true});
  await expect.poll(()=>page.evaluate(()=>(window as unknown as {integrationStageTest:{checked:unknown}}).integrationStageTest.checked!==undefined)).toBe(true);
  await release('checked');await expect(result).toHaveAttribute('data-checked','yes');
  await expect(workspace.getByRole('button',{name:'Export derivation'})).toBeEnabled();
  await page.screenshot({path:info.outputPath('verified-with-saved-file.png'),fullPage:true});
  await workspace.getByRole('button',{name:'Copy LaTeX'}).click();await expect.poll(()=>page.evaluate(()=>window.__calcwizClipboardText)).toBe(copied);

  await begin('\\int e^x\\,dx');await workspace.getByRole('button',{name:'Stop',exact:true}).click();
  await expect(workspace.getByTestId('integration-unchecked')).toHaveText('Not checked');await expect(result).toHaveAttribute('data-checked','no');
  await page.screenshot({path:info.outputPath('verification-stopped.png'),fullPage:true});
  await release('checked');await expect(result).toHaveAttribute('data-checked','no');

  await begin('\\int x\\,dx');await page.evaluate(()=>(window as unknown as {integrationStageTest:{exhausted:boolean}}).integrationStageTest.exhausted=true);
  await expect.poll(()=>page.evaluate(()=>(window as unknown as {integrationStageTest:{checked:unknown}}).integrationStageTest.checked!==undefined)).toBe(true);
  await release('checked');await expect(workspace.getByText('Not checked: verification stopped (work).')).toBeVisible();
  await page.screenshot({path:info.outputPath('verification-exhausted.png'),fullPage:true});

  await page.evaluate(()=>{const s=(window as unknown as {integrationStageTest:{exhausted:boolean;failed:boolean}}).integrationStageTest;s.exhausted=false;s.failed=true;});
  await begin('\\int x^2\\,dx');await expect.poll(()=>page.evaluate(()=>(window as unknown as {integrationStageTest:{checked:unknown}}).integrationStageTest.checked!==undefined)).toBe(true);
  await release('checked');await expect(result).toHaveAttribute('data-checked','failed');await expect(result.getByRole('alert')).toContainText('Verification failed — Controlled checking interruption');
  await expect(result.locator('.ni-formal-answer')).toBeVisible();
  await expect(result.getByRole('button',{name:'Export derivation'})).toBeDisabled();
  await page.screenshot({path:info.outputPath('verification-failed.png'),fullPage:true});

  await page.evaluate(()=>(window as unknown as {integrationStageTest:{failed:boolean}}).integrationStageTest.failed=false);
  await begin('\\int \\frac{e^x}{x}\\,dx');await expect(workspace.getByRole('heading',{name:'Proposed non-elementarity'})).toBeVisible();
  await page.screenshot({path:info.outputPath('negative-candidate.png'),fullPage:true});
  await expect.poll(()=>page.evaluate(()=>(window as unknown as {integrationStageTest:{checked:unknown}}).integrationStageTest.checked!==undefined)).toBe(true);
  await release('checked');await expect(result).toHaveAttribute('data-checked','yes');
  await expect(workspace.getByRole('heading',{name:'Verified non-elementary'})).toBeVisible();
  await expect(workspace.getByRole('button',{name:'Export derivation'})).toBeEnabled();
  await page.screenshot({path:info.outputPath('verified-non-elementary.png'),fullPage:true});
});
