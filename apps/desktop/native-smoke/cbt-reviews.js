// Exercise the real SQLite CBT projection, weekly freshness and timeline source links.
(() => {
  const STEP='A fictional five-minute outline.';
  const NOTES='Synthetic native weekly reflection to restore.';
  const state=(window.__ttdSmoke={done:false,scenario:'cbt-reviews'});
  const sleep=(ms)=>new Promise((resolve)=>setTimeout(resolve,ms));
  const text=(element)=>(element?.textContent??'').replace(/\s+/g,' ').trim();
  const button=(name)=>[...document.querySelectorAll('button')].find((element)=>text(element)===name);
  async function waitFor(probe,label) {
    state.phase=label;
    for(let i=0;i<200;i++){const value=probe();if(value)return value;await sleep(100);}
    throw new Error(`Timed out waiting for ${label}`);
  }
  async function open(name) { (await waitFor(()=>button(name),name)).click();await waitFor(()=>text(document.querySelector('h1'))===name,`${name} heading`); }
  const watchdog=setTimeout(()=>Object.assign(state,{done:true,ok:false,error:'Timed out in native CBT projection',visibleText:text(document.body).slice(0,800)}),25000);
  (async()=>{
    try {
      await open('Weekly Review');
      await waitFor(()=>text(document.querySelector('[aria-label="CBT and ACT reflection"]')).includes('1 exercise started, 0 completed'),'distinct worksheet counts');
      await waitFor(()=>text(document.querySelector('[aria-label="CBT and ACT reflection"]')).includes(STEP),'native CBT source');
      button('Recalculate local summary').click();
      await waitFor(()=>text(document.querySelector('[aria-label="Optional local summary"]')).includes('Not yet: 1'),'explicit unknown outcome in summary');
      await open('The Path So Far');
      const layer=await waitFor(()=>[...document.querySelectorAll('input[type="checkbox"]')].find((element)=>[...(element.labels??[])].some((label)=>text(label)==='CBT and ACT exercises and action plans')),'CBT layer');
      if(layer.checked)throw new Error('The CBT layer must initially be off');
      layer.click(); await waitFor(()=>text(document.body).includes(STEP),'projected action plan');
      (await waitFor(()=>button('Open action plan'),'action source link')).click();
      await waitFor(()=>text(document.querySelector('h2')).includes('A small action'),'saved action editor');
      const included=await waitFor(()=>[...document.querySelectorAll('[role="switch"]')].find((element)=>[...(element.labels??[])].some((label)=>text(label).includes('Include this plan in insights'))),'plan insight choice');
      included.click(); await sleep(100); button('Save and return to exercises').click();
      await waitFor(()=>button('Review small action'),'saved exclusion');
      await open('Weekly Review');
      await waitFor(()=>document.querySelector('[aria-label="CBT and ACT reflection"]')&&!text(document.querySelector('[aria-label="CBT and ACT reflection"]')).includes(STEP),'removed weekly projection');
      await waitFor(()=>text(document.body).includes('Sources changed.'),'invalidated generated summary');
      const notes=[...document.querySelectorAll('textarea')].find((element)=>[...(element.labels??[])].some((label)=>text(label).startsWith('Your notes')));
      await waitFor(()=>notes?.value===NOTES,'preserved authored notes');
      await open('The Path So Far');
      await waitFor(()=>document.querySelector('.path-chronology'),'refreshed timeline');
      if(text(document.querySelector('.path-chronology')).includes(STEP))throw new Error('Excluded action remained in timeline');
      const retained=[...document.querySelectorAll('input[type="checkbox"]')].find((element)=>[...(element.labels??[])].some((label)=>text(label)==='CBT and ACT exercises and action plans'));
      if(!retained?.checked)throw new Error('The layer choice did not survive source navigation');
      clearTimeout(watchdog);
      Object.assign(state,{done:true,ok:true,weekly:true,timeline:true,sourceNavigation:true,sourceExclusion:true,notesPreserved:true});
    }catch(error){clearTimeout(watchdog);Object.assign(state,{done:true,ok:false,error:String(error),visibleText:text(document.body).slice(0,800)});}
  })();
})();
