const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch(); const p = await b.newPage({viewport:{width:1600,height:950}});
  const errs=[]; p.on('pageerror', e => errs.push('PAGEERROR: '+e.message));
  p.on('console', m => { if (m.type()==='error') errs.push(m.text()); }); p.on('dialog', d => d.accept());
  await p.goto('file://' + require('path').resolve(process.argv[2]));
  await p.waitForSelector('#dlg-start[open]'); await p.check('input[name=src][value=mod]'); await p.click('#st-go');
  await p.waitForSelector('#list .row');
  const t0 = Date.now();
  await p.click('#b-lint'); await p.waitForSelector('#dlg-lint[open]');
  console.log('mo hop ms', Date.now()-t0);
  console.log('tieu de:', (await p.textContent('#dlg-lint .dh p')).trim());
  console.log('nhom:', await p.locator('#dlg-lint .cg').count(), 'dong:', await p.locator('#dlg-lint .cg-r').count());
  const txt = await p.textContent('#dlg-lint .db');
  for (const [name, re] of [['Mech locomotor', /Mech cua Tiberian Sun|Mech của Tiberian Sun/],
                            ['VeteranAbillities', /thừa một chữ L/],
                            ['UIName thieu CSF', /không có chữ/],
                            ['tro sai muc', /không có mục đó/]])
    console.log((re.test(txt) ? 'CO   ' : 'THIEU') + ' - ' + name);
  const heads = await p.$$eval('#dlg-lint .db h3', hs => hs.map(h => h.textContent.replace(/\s+/g,' ').trim()));
  console.log(heads.join(' || '));
  const first = await p.$$eval('#dlg-lint .cg-r .h', ns => ns.slice(0,6).map(n => n.textContent));
  console.log(first.join('\n'));
  await p.screenshot({path:'lint.png', fullPage:false});
  // Xem -> dieu huong
  await p.locator('#dlg-lint [data-go]').first().click(); await p.waitForTimeout(300);
  console.log('hop dong?', await p.locator('#dlg-lint[open]').count(), 'xem:', (await p.textContent('#detail h2').catch(()=>'?')||'').trim().slice(0,40));
  // bang Thay doi: gia tri de hieu
  await p.click('#b-changes'); await p.waitForSelector('#dlg-changes[open]');
  const ov = await p.$$eval('#dlg-changes .ov', ns => ns.map(n => n.textContent).filter(t => /Walk|Drive|Mech|Linh|Lính|Bộ binh|Đi bộ/.test(t)).slice(0,4));
  console.log('gia tri dich:', ov.join(' | ') || '(khong thay)');
  console.log('errors', JSON.stringify(errs));
  await b.close();
})();
