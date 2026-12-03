(async () => {
  'use strict';
  const {base, phase} = window.__SMOKE__;
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  const assert = (value, message) => { if (!value) throw new Error(message); };
  const http = async (path, data) => {
    const response = await fetch(base + path, data === undefined ? {} : {
      method: 'POST', body: JSON.stringify(data),
    });
    const result = await response.json();
    if (!response.ok) throw new Error(JSON.stringify(result));
    return result;
  };
  const report = (kind, data = {}) => http('/report', {kind, phase, ...data});
  const wait = async (check, label) => {
    const end = Date.now() + 20000;
    while (Date.now() < end) {
      const result = await check();
      if (result) return result;
      await sleep(100);
    }
    throw new Error(`Timeout: ${label}`);
  };
  const invoke = (command, args = {}) => window.__TAURI__.core.invoke(command, args);
  const accounts = async () => (await invoke('list_accounts')).accounts;
  const row = id => [...document.querySelectorAll('li.account-item')].find(li =>
    li.querySelector(`[data-id="${id}"]`));
  const idle = () => document.querySelector('#account-form')?.getAttribute('aria-busy') === 'false';
  const click = async selector => {
    await wait(() => idle() && document.querySelector(selector) && !document.querySelector(selector).disabled,
      `enabled ${selector}`);
    document.querySelector(selector).click();
  };
  const action = (id, name) => click(`[data-action="${name}"][data-id="${id}"]`);
  const fill = (selector, value) => {
    const input = document.querySelector(selector);
    input.value = value;
    input.dispatchEvent(new Event('input', {bubbles: true}));
  };
  const submit = async (form, input, value) => {
    await wait(idle, 'form idle');
    if (input) fill(input, value);
    document.querySelector(form).requestSubmit();
  };
  const rejected = async (command, args) => {
    let denied = false;
    try { await invoke(command, args); } catch (_) { denied = true; }
    assert(denied, `${command} unexpectedly accepted ${JSON.stringify(args)}`);
  };
  const refreshed = async () => {
    await click('#refresh-accounts');
    await wait(idle, 'refresh complete');
  };
  const evidence = async cycle => {
    const state = await http('/state');
    const events = state.events.filter(e => e.cycle === cycle);
    const failure = events.find(e => e.kind === 'failure');
    assert(!failure, JSON.stringify(failure));
    return events;
  };
  const ready = async (cycle, marker, existing) => wait(async () => {
    const events = await evidence(cycle);
    for (const role of ['account', 'direct', 'blank', 'nested']) {
      if (!events.some(e => e.kind === 'basic-ready' && e.role === role)) return false;
      const storage = events.find(e => e.kind === 'storage' && e.role === role);
      assert(storage.marker === marker, `${cycle}/${role}: wrong profile`);
      const expected = role === 'account' && !existing ? null : marker;
      assert(storage.before === expected && storage.cookieBefore === expected,
        `${cycle}/${role}: localStorage/cookie isolation or persistence failed: ${JSON.stringify(storage)}`);
      assert(events.some(e => e.kind === 'acl' && e.role === role), `${role}: ACL missing`);
      if (role !== 'account') assert(events.some(e => e.kind === 'opener' && e.role === role), 'Missing opener proof');
    }
    for (const [role, key] of [['account', 'd'], ['account', 'b'], ['direct', 'n']]) {
      if (!events.some(e => e.kind === 'gesture' && e.role === role && e.key === key && e.trusted)) return false;
    }
    return events;
  }, `fixture ${cycle}`);
  const stopped = async cycles => {
    // Allow queued requests to drain, then prove no child keeps heartbeating.
    await sleep(2000);
    const stamp = async () => (await http('/state')).events
      .filter(e => cycles.includes(e.cycle) && e.kind === 'heartbeat').length;
    const count = await stamp();
    await sleep(1600);
    assert(await stamp() === count, `Views still alive after close: ${cycles}`);
    await report('closed-views', {cycles, heartbeatCount: count});
  };
  let context;
  try {
    await wait(() => window.__TAURI__?.core?.invoke && idle() && document.querySelector('li.account-item'),
      'dashboard controller/default row');
    let snapshot = await accounts();
    if (phase === 1) {
      assert(snapshot.length === 1 && snapshot[0].id === '5b9e6a7f-2032-4d19-a86f-d32a6b4219c5' &&
        snapshot[0].name === 'Akun utama' && !snapshot[0].archived, 'Default account mismatch');
      assert(row(snapshot[0].id).querySelector('.account-name').textContent === 'Akun utama', 'Default DOM mismatch');
      const add = async name => {
        await submit('#account-form', '#account-name', name);
        return wait(async () => {
          const account = (await accounts()).find(a => a.name === name.trim());
          return idle() && account && row(account.id) && account;
        }, `create UI ${name}`);
      };
      const a = await add('  Temporary A  ');
      const payload = '<img src=x onerror=alert(1)>';
      const b = await add(payload);
      assert(row(b.id).querySelector('.account-name').textContent === payload && !row(b.id).querySelector('img'),
        'XSS name must render as literal text');
      for (const [account, name] of [[a, 'Harness A'], [b, 'Harness B']]) {
        assert(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(account.id), 'Not UUIDv4');
        await action(account.id, 'rename');
        await wait(() => document.querySelector('#rename-dialog').open, 'rename dialog');
        await submit('#rename-form', '#rename-name', name);
        await wait(() => !document.querySelector('#rename-dialog').open &&
          row(account.id)?.querySelector('.account-name').textContent === name, 'rename DOM');
      }
      await action(b.id, 'archive');
      await wait(() => document.querySelector('#archive-dialog').open, 'archive confirmation');
      assert(!(await accounts()).find(item => item.id === b.id).archived, 'Archived before confirmation');
      await submit('#archive-form');
      await wait(async () => (await accounts()).find(item => item.id === b.id).archived, 'archive backend');
      await rejected('open_account', {id: b.id});
      await click('#show-archived');
      await wait(() => !document.querySelector('#archived-section').hidden &&
        document.querySelector(`#archived-list [data-id="${b.id}"]`), 'archived DOM');
      await action(b.id, 'restore');
      await wait(() => document.querySelector(`#account-list [data-id="${b.id}"]`), 'restore DOM');
      for (const name of ['', '   ', 'x'.repeat(61), 'bad\u0001name']) {
        await rejected('create_account', {name});
        await rejected('rename_account', {id: a.id, name});
      }
      await rejected('open_account', {id: '00000000-0000-4000-8000-000000000000'});
      context = {a: a.id, b: b.id};
      await http('/context', context);
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      await sleep(300);
      await http('/action', {action: 'capture', label: 'dashboard'});
      await report('dashboard-ui', {snapshot: await accounts(), xssLiteral: true});
    } else {
      context = (await http('/state')).context;
      assert(snapshot.length === 3 && snapshot.some(a => a.id === context.a && a.name === 'Harness A') &&
        snapshot.some(a => a.id === context.b && a.name === 'Harness B'), 'Registry did not persist');
    }
    const openedCycles = [];
    const open = async (id, marker, suffix, existing, concurrent = false) => {
      const cycle = `${phase}-${marker}-${suffix}`;
      await http('/assignment', {marker, cycle});
      if (concurrent) await Promise.all([invoke('open_account', {id}), invoke('open_account', {id})]);
      else await action(id, 'open');
      const basic = role => wait(async () => (await evidence(cycle)).some(e =>
        e.kind === 'basic-ready' && e.role === role), `${cycle}/${role} basic-ready`);
      const popup = async (target, shortcut, role) => {
        const before = new Set((await http('/action', {action: 'windows'})).map(w => w.id));
        const source = await http('/action', {action: 'key', ...target, key: shortcut});
        await basic(role);
        const added = (await http('/action', {action: 'windows'}))
          .filter(w => w.title === 'Muse' && !before.has(w.id));
        assert(added.length === 1, `${cycle}/${role}: expected one new native Muse popup: ${JSON.stringify(added)}`);
        await report('popup-window', {cycle, marker, role, windowId: added[0].id,
          sourceWindowId: source.id, shortcut});
        return added[0].id;
      };
      await basic('account');
      const root = {pattern: `^Harness ${marker}$`};
      const direct = await popup(root, 'd', 'direct');
      const nested = await popup({windowId: direct}, 'n', 'nested');
      const blank = await popup(root, 'b', 'blank');
      const events = await ready(cycle, marker, existing);
      await refreshed();
      assert((await accounts()).find(a => a.id === id).isOpen, 'Open state missing');
      assert(new Set(events.filter(e => e.kind === 'storage' && e.role === 'account').map(e => e.instance)).size === 1,
        'Duplicate native account view from concurrent opens');
      openedCycles.push(cycle);
      await report('profile-verified', {cycle, marker, existing, concurrent,
        nativePopupIds: {direct, nested, blank}});
      return cycle;
    };
    const a1 = await open(context.a, 'A', 'initial', phase === 2, phase === 1);
    const b1 = await open(context.b, 'B', 'initial', phase === 2);
    const accountLoads = (await evidence(a1)).filter(e => e.kind === 'storage' && e.role === 'account');
    assert(new Set(accountLoads.map(e => e.instance)).size === 1, 'Late duplicate account view');
    await report('concurrent-load-count', {cycle: a1, loads: accountLoads.length});
    await http('/action', {action: 'capture', label: phase === 1 ? 'accounts' : 'restart'});
    if (phase === 1) {
      await http('/action', {action: 'close', pattern: '^Harness A$'});
      await wait(async () => !(await accounts()).find(a => a.id === context.a).isOpen, 'native X close state');
      await stopped([a1]);
      await action(context.b, 'close');
      await wait(async () => !(await accounts()).find(a => a.id === context.b).isOpen, 'UI close B');
      await stopped([b1]);
      await open(context.a, 'A', 'reopen', true);
      await open(context.b, 'B', 'reopen', true);
      // Leave both complete popup groups open for Python's dashboard WM_DELETE test.
      assert((await accounts()).filter(a => a.isOpen).length === 2, 'Shutdown test needs both groups open');
    } else {
      await click('#close-all');
      await wait(async () => (await accounts()).every(a => !a.isOpen), 'close all snapshot');
      await stopped(openedCycles);
    }
    await report('done', {snapshot: await accounts(), openCycles: openedCycles,
      shutdownWithOpenGroups: phase === 1});
  } catch (error) {
    await report('failure', {error: String(error), stack: error.stack,
      dom: document.documentElement.outerHTML, snapshot: await accounts().catch(() => null)}).catch(() => {});
  }
})();
