'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { validateName, deriveAccounts, createDashboard, mountDashboard } = require('../ui/app.js');

const id = 'a5d34677-04ce-4da8-9e4b-1717d09e7890';
const account = (overrides = {}) => ({ id, name: 'Akun kerja', archived: false, isOpen: false, ...overrides });
const snapshot = (...accounts) => ({ accounts });

function harness(invoke) {
  const seen = { models: [], errors: [], statuses: [], busy: [], available: null };
  const view = {
    render: (model) => seen.models.push(model),
    error: (message) => seen.errors.push(message),
    status: (message) => seen.statuses.push(message),
    setBusy: (busy) => seen.busy.push(busy),
    setAvailable: (available) => { seen.available = available; },
  };
  return { controller: createDashboard({ invoke, view }), seen };
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

test('name validation trims names but does not rewrite user text', () => {
  assert.equal(validateName('  Nama kerja  '), 'Nama kerja');
  assert.equal(validateName('<img src=x onerror=alert(1)>'), '<img src=x onerror=alert(1)>');
  assert.equal(validateName('é'.repeat(60)), 'é'.repeat(60));
  assert.equal(validateName('😀'.repeat(60)), '😀'.repeat(60));
});

test('blank, overlong and control-character names produce meaningful errors', () => {
  assert.throws(() => validateName('  '), /Masukkan nama akun/);
  assert.throws(() => validateName('a'.repeat(61)), /maksimal 60 karakter/);
  for (const name of ['A\nB', '\tAkun', 'A\u0000B', 'A\u007fB', 'A\u009fB']) {
    assert.throws(() => validateName(name), /karakter kontrol/);
  }
});

test('derived model separates archives and counts only local active windows', () => {
  const accounts = [account(), account({ id: 'second', isOpen: true }),
    account({ id: 'archived', archived: true, isOpen: true })];
  const model = deriveAccounts(accounts);
  assert.equal(model.active.length, 2);
  assert.equal(model.archived.length, 1);
  assert.equal(model.openCount, 1);
  assert.equal(accounts.length, 3);
});

test('missing native transport fails closed without simulated data', async () => {
  const { controller, seen } = harness(undefined);
  assert.equal(controller.available, false);
  assert.equal(seen.available, false);
  assert.equal(seen.errors.at(-1), 'Buka dashboard melalui aplikasi Muse Hub.');
  assert.equal(await controller.refresh(), false);
  assert.equal(await controller.mutate('create', { name: 'Akun' }), false);
  controller.clearError();
  assert.equal(seen.errors.length, 1);
  assert.deepEqual(seen.models.at(-1).active, []);
});

test('create sends trimmed camelCase payload and uses returned full snapshot', async () => {
  const calls = [];
  const { controller, seen } = harness(async (command, payload) => {
    calls.push([command, payload]);
    return snapshot(account({ name: 'Akun baru' }));
  });
  assert.equal(await controller.mutate('create', { name: '  Akun baru  ', ignored: true }), true);
  assert.deepEqual(calls, [['create_account', { name: 'Akun baru' }]]);
  assert.equal(seen.models.at(-1).active[0].name, 'Akun baru');
  assert.deepEqual(seen.busy, [true, false]);
  assert.equal(seen.statuses.length, 1);
});

test('invalid names do not invoke native commands', async () => {
  let calls = 0;
  const { controller, seen } = harness(async () => { calls += 1; return snapshot(); });
  assert.equal(await controller.mutate('create', { name: ' ' }), false);
  assert.equal(await controller.mutate('create', { name: 'A\nB' }), false);
  assert.equal(calls, 0);
  assert.match(seen.errors.at(-1), /karakter kontrol/);
});

test('rename, archive and restore address stable IDs and replace snapshots', async () => {
  const calls = [];
  const responses = [snapshot(account()), snapshot(account({ name: 'Baru' })),
    snapshot(account({ name: 'Baru', archived: true })), snapshot(account({ name: 'Baru' }))];
  const { controller, seen } = harness(async (command, payload) => {
    calls.push([command, payload]);
    return responses.shift();
  });
  await controller.refresh();
  assert.equal(await controller.mutate('rename', { id, name: ' Baru ' }), true);
  assert.equal(await controller.mutate('archive', { id }), true);
  assert.equal(seen.models.at(-1).active.length, 0);
  assert.equal(seen.models.at(-1).archived[0].id, id);
  assert.match(seen.statuses.at(-1), /Tampilkan arsip/);
  assert.equal(await controller.mutate('restore', { id }), true);
  assert.deepEqual(calls, [
    ['list_accounts', {}], ['rename_account', { id, name: 'Baru' }],
    ['archive_account', { id }], ['restore_account', { id }],
  ]);
  assert.equal(seen.models.at(-1).archived.length, 0);
});

test('open, close and close all only invoke the contracted commands', async () => {
  const calls = [];
  const { controller, seen } = harness(async (command, payload) => {
    calls.push([command, payload]);
    return snapshot(account({ isOpen: command === 'open_account' }));
  });
  await controller.refresh();
  await controller.mutate('open', { id });
  assert.equal(seen.models.at(-1).openCount, 1);
  await controller.mutate('close', { id });
  await controller.mutate('closeAll', { id: 'ignored' });
  assert.deepEqual(calls.slice(1), [
    ['open_account', { id }], ['close_account', { id }], ['close_all_accounts', {}],
  ]);
  assert.equal(seen.models.at(-1).openCount, 0);
});

test('unknown actions and IDs cannot dispatch arbitrary native commands', async () => {
  let calls = 0;
  const { controller, seen } = harness(async () => { calls += 1; return snapshot(); });
  assert.equal(await controller.mutate('future_command', {}), false);
  assert.equal(await controller.mutate('toString', {}), false);
  assert.equal(await controller.mutate('rename', { id, name: 'Baru' }), false);
  assert.equal(calls, 0);
  assert.match(seen.errors.at(-1), /Akun tidak ditemukan/);
});

test('repeated creates run exactly once while pending, and polling cannot race them', async () => {
  const pending = deferred();
  const calls = [];
  const { controller, seen } = harness((command, payload) => {
    calls.push([command, payload]);
    return pending.promise;
  });
  const create = controller.mutate('create', { name: 'Baru' });
  assert.equal(controller.busy, true);
  assert.equal(await controller.mutate('create', { name: 'Baru' }), false);
  assert.equal(await controller.refresh(), false);
  assert.equal(calls.length, 1);
  pending.resolve(snapshot(account({ name: 'Baru' })));
  assert.equal(await create, true);
  assert.equal(controller.busy, false);
  assert.equal(seen.models.at(-1).active[0].name, 'Baru');
});

test('in-flight refresh serializes mutations and prevents an older snapshot overwriting a mutation', async () => {
  const pending = deferred();
  const calls = [];
  const { controller, seen } = harness((command) => {
    calls.push(command);
    return command === 'list_accounts' ? pending.promise : Promise.resolve(snapshot(account({ name: 'Baru' })));
  });
  const refresh = controller.refresh();
  assert.equal(await controller.refresh(), false);
  assert.equal(await controller.mutate('create', { name: 'Baru' }), false);
  pending.resolve(snapshot(account({ name: 'Lama' })));
  await refresh;
  await controller.mutate('rename', { id, name: 'Baru' });
  assert.deepEqual(calls, ['list_accounts', 'rename_account']);
  assert.equal(seen.models.at(-1).active[0].name, 'Baru');
});

test('native rejections keep the last snapshot and re-enable controls for retry', async () => {
  let attempts = 0;
  const { controller, seen } = harness(async (command) => {
    if (command === 'list_accounts') return snapshot(account());
    attempts += 1;
    if (attempts === 1) throw new Error('Nama akun sudah digunakan.');
    return snapshot(account({ name: 'Baru' }));
  });
  await controller.refresh();
  assert.equal(await controller.mutate('rename', { id, name: 'Baru' }), false);
  assert.equal(controller.busy, false);
  assert.equal(seen.busy.at(-1), false);
  assert.equal(seen.models.at(-1).active[0].name, 'Akun kerja');
  assert.equal(seen.errors.at(-1), 'Nama akun sudah digunakan.');
  assert.equal(seen.statuses.length, 0);
  assert.equal(await controller.mutate('rename', { id, name: 'Baru' }), true);
  assert.equal(seen.errors.at(-1), '');
});

test('polling updates native-close state without status announcement spam', async () => {
  const responses = [snapshot(account({ isOpen: true })), snapshot(account()), snapshot(account())];
  const { controller, seen } = harness(async () => responses.shift());
  await controller.refresh();
  assert.equal(seen.models.at(-1).openCount, 1);
  await controller.refresh();
  assert.equal(seen.models.at(-1).openCount, 0);
  assert.deepEqual(seen.statuses, []);
  await controller.refresh({ announce: true });
  assert.deepEqual(seen.statuses, ['Daftar akun diperbarui.']);
});

test('mount announces startup once and preserves plain-text shutdown errors during polling', async () => {
  const nodes = new Map();
  const stubNode = () => ({
    textContent: '',
    listeners: {},
    setAttribute() {},
    append() {},
    replaceChildren() {},
    addEventListener(type, listener) { this.listeners[type] = listener; },
    querySelector: () => stubNode(),
    querySelectorAll: () => [],
  });
  const document = {
    visibilityState: 'visible',
    getElementById(id) {
      if (!nodes.has(id)) nodes.set(id, stubNode());
      return nodes.get(id);
    },
    createElement: stubNode,
    querySelectorAll: () => [],
    addEventListener() {},
  };
  const status = document.getElementById('status');
  let statusText = 'Memuat akun...';
  const announcements = [];
  Object.defineProperty(status, 'textContent', {
    get: () => statusText,
    set(value) { statusText = value; announcements.push(value); },
  });
  const initial = deferred();
  let calls = 0;
  let poll;
  let pollFails = false;
  const listeners = new Map();
  const window = {
    __TAURI__: { core: { invoke(command) {
      assert.equal(command, 'list_accounts');
      calls += 1;
      if (pollFails) return Promise.reject(new Error('Poll gagal.'));
      return calls === 1 ? initial.promise : Promise.resolve(snapshot());
    } } },
    setTimeout(callback) { poll = callback; return 1; },
    clearTimeout() {},
    addEventListener(type, listener) { listeners.set(type, listener); },
  };

  mountDashboard(document, window);
  assert.equal(status.textContent, 'Memuat akun...');
  initial.resolve(snapshot());
  await initial.promise;
  assert.equal(status.textContent, 'Daftar akun diperbarui.');
  await poll();
  assert.equal(calls, 2);
  assert.deepEqual(announcements, ['Daftar akun diperbarui.']);

  const error = document.getElementById('error');
  Object.defineProperty(error, 'innerHTML', {
    set() { assert.fail('Shutdown errors must never be rendered as HTML'); },
  });
  const shutdownError = '<img src=x onerror="alert(1)"> Gagal menutup jendela.';
  listeners.get('muse-hub-error')({ detail: shutdownError });
  assert.equal(error.textContent, shutdownError);
  assert.equal(error.hidden, false);
  for (const detail of [undefined, null, 42, { message: 'Jangan tampilkan' }]) {
    listeners.get('muse-hub-error')({ detail });
    assert.equal(error.textContent, shutdownError);
  }
  pollFails = true;
  await poll();
  pollFails = false;
  await poll();
  assert.equal(error.textContent, shutdownError);
  assert.deepEqual(announcements, ['Daftar akun diperbarui.']);
  const nameInput = document.getElementById('account-name');
  nameInput.setCustomValidity = () => {};
  nameInput.listeners.input();
  assert.equal(error.textContent, '');
  assert.equal(error.hidden, true);
});

test('successful background polls do not hide validation or mutation failures', async () => {
  const { controller, seen } = harness(async (command) => {
    if (command === 'create_account') throw 'Penyimpanan akun gagal.';
    return snapshot();
  });
  await controller.mutate('create', { name: ' ' });
  await controller.refresh();
  assert.equal(seen.errors.at(-1), 'Masukkan nama akun.');
  await controller.mutate('create', { name: 'Baru' });
  await controller.refresh();
  assert.equal(seen.errors.at(-1), 'Penyimpanan akun gagal.');
  controller.clearError();
  assert.equal(seen.errors.at(-1), '');
});

test('string errors and malformed snapshots remain visible without erasing valid data', async () => {
  const responses = [snapshot(account()), 'reject', null, snapshot()];
  const { controller, seen } = harness(async () => {
    const response = responses.shift();
    if (response === 'reject') throw '<b>Gagal membuka akun</b>';
    return response;
  });
  await controller.refresh();
  assert.equal(await controller.refresh(), false);
  assert.equal(seen.errors.at(-1), '<b>Gagal membuka akun</b>');
  assert.equal(await controller.refresh(), false);
  assert.match(seen.errors.at(-1), /Data akun.*tidak valid/);
  assert.equal(seen.models.at(-1).active.length, 1);
  assert.equal(await controller.refresh(), true);
  assert.equal(seen.models.at(-1).active.length, 0);
});
