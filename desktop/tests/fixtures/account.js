(async () => {
  'use strict';
  const instance = crypto.randomUUID();
  const query = new URLSearchParams(location.search);
  const role = query.get('role') || 'account';
  let marker, cycle;
  const report = async (kind, data = {}) => {
    const response = await fetch('/report', {method: 'POST', body: JSON.stringify({
      kind, instance, role, marker, cycle, ...data,
    })});
    if (!response.ok) throw new Error(`Reporting failed: ${response.status}`);
  };
  const deadline = async predicate => {
    const end = Date.now() + 10000;
    while (Date.now() < end) {
      if (predicate()) return;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    throw new Error('Native IPC bridge missing after 10s (not an ACL rejection)');
  };
  const failure = error => report('failure', {error: String(error), stack: error.stack,
    dom: document.body.innerHTML}).catch(() => {});
  try {
    const assignment = await (await fetch('/assignment')).json();
    cycle = query.get('cycle') || assignment.cycle;
    const before = localStorage.getItem('harness-marker');
    const cookieBefore = document.cookie.split('; ').find(s => s.startsWith('harness-marker='))?.split('=')[1] || null;
    marker = before || assignment.marker;
    if (!marker) throw new Error('Missing synthetic assignment');
    localStorage.setItem('harness-marker', marker);
    document.cookie = `harness-marker=${marker}; Max-Age=3600; Path=/; SameSite=Lax`;
    document.title = role === 'account' ? `Muse Hub - Harness ${marker}` : `Fixture ${marker} ${role}`;
    document.querySelector('#evidence').textContent = JSON.stringify({marker, before, cookieBefore, role}, null, 2);
    await report('storage', {before, cookieBefore, cookieAfter: document.cookie});
    await deadline(() => typeof window.__TAURI__?.core?.invoke === 'function');
    let rejection;
    try {
      await window.__TAURI__.core.invoke('create_account', {name: 'REMOTE MUST NOT CREATE'});
    } catch (error) {
      rejection = String(error);
    }
    if (!rejection || !/permission|denied|not.allowed|forbidden|unauthorized/i.test(rejection)) {
      throw new Error(`Remote IPC was not explicitly denied: ${rejection || 'command succeeded'}`);
    }
    await report('acl', {rejection});
    const children = new Set();
    window.addEventListener('message', event => {
      if (event.origin !== location.origin || event.data?.type !== 'harness-child') return;
      if (!children.has(event.source)) return;
      event.source.postMessage({type: 'harness-parent', marker}, location.origin);
    });
    if (window.opener) {
      const handshake = new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error('opener/postMessage handshake failed')), 10000);
        window.addEventListener('message', event => {
          if (event.origin === location.origin && event.source === window.opener &&
              event.data?.type === 'harness-parent' && event.data.marker === marker) {
            clearTimeout(timer);
            resolve();
          }
        });
      });
      window.opener.postMessage({type: 'harness-child'}, location.origin);
      await handshake;
      await report('opener', {ok: true});
    } else if (role !== 'account') {
      throw new Error('Popup lost window.opener');
    }
    const open = (childRole, blank = false) => {
      const url = `/popup?role=${childRole}&cycle=${encodeURIComponent(cycle)}${blank ? '&blank=1' : ''}`;
      const child = window.open(blank ? 'about:blank' : url, '_blank');
      if (!child) throw new Error(`window.open blocked for ${childRole}`);
      children.add(child);
      if (blank) child.location.href = url;
    };
    const shortcuts = role === 'account' ? {d: ['direct', false], b: ['blank', true]}
      : role === 'direct' ? {n: ['nested', false]} : {};
    const launched = new Set();
    const activate = (event, key) => {
      if (!shortcuts[key] || launched.has(key)) return;
      event.preventDefault();
      try {
        if (!event.isTrusted) throw new Error('Popup requires a trusted native input event');
        // Keep window.open synchronous inside the real input event's activation.
        open(...shortcuts[key]);
        launched.add(key);
        void report('gesture', {key, trusted: event.isTrusted, eventType: event.type}).catch(failure);
      } catch (error) {
        void failure(error);
      }
    };
    for (const [key, [childRole]] of Object.entries(shortcuts)) {
      const button = document.querySelector(`#open-${childRole}`);
      button.disabled = false;
      button.addEventListener('click', event => activate(event, key));
    }
    window.addEventListener('keydown', event => {
      if (!event.repeat && !event.ctrlKey && !event.altKey && !event.metaKey) activate(event, event.key.toLowerCase());
    });
    document.body.tabIndex = -1;
    document.body.focus();
    setInterval(() => { void report('heartbeat').catch(() => {}); }, 700);
    await report('basic-ready');
  } catch (error) {
    await failure(error);
  }
})();
