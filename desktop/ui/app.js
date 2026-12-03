(function (root) {
  'use strict';

  const TRANSPORT_ERROR = 'Buka dashboard melalui aplikasi Muse Hub.';
  const commands = {
    create: 'create_account', rename: 'rename_account', archive: 'archive_account',
    restore: 'restore_account', open: 'open_account', close: 'close_account',
    closeAll: 'close_all_accounts',
  };
  const announcements = {
    create: 'Akun ditambahkan.', rename: 'Nama akun diperbarui.',
    archive: 'Akun diarsipkan. Sesi tetap tersimpan; aktifkan Tampilkan arsip untuk memulihkannya.',
    restore: 'Akun dipulihkan.', open: 'Jendela Muse dibuka atau difokuskan.',
    close: 'Jendela akun ditutup. Sesi tetap tersimpan.',
    closeAll: 'Semua jendela akun ditutup. Sesi tetap tersimpan.',
  };

  function validateName(value) {
    if (typeof value !== 'string' || !value.trim()) {
      throw new Error('Masukkan nama akun.');
    }
    if (/[\u0000-\u001f\u007f-\u009f]/u.test(value)) {
      throw new Error('Nama akun tidak boleh berisi karakter kontrol.');
    }
    const name = value.trim();
    if (Array.from(name).length > 60) {
      throw new Error('Nama akun maksimal 60 karakter.');
    }
    return name;
  }

  function deriveAccounts(accounts) {
    const active = accounts.filter((account) => !account.archived);
    return {
      active,
      archived: accounts.filter((account) => account.archived),
      openCount: active.filter((account) => account.isOpen).length,
    };
  }

  function createDashboard({ invoke, view }) {
    let accounts = [];
    let busy = false;
    let errorSource = null;
    const available = typeof invoke === 'function';
    view.setAvailable(available);
    view.render(deriveAccounts(accounts));
    if (!available) view.error(TRANSPORT_ERROR);

    function showError(message, source) {
      errorSource = message ? source : null;
      view.error(message);
    }

    async function request(command, payload, announcement, source) {
      // One IPC request at a time: a poll can never replace a newer mutation.
      if (busy || !available) return false;
      busy = true;
      view.setBusy(true);
      try {
        const snapshot = await invoke(command, payload);
        if (!snapshot || !Array.isArray(snapshot.accounts)) {
          throw new Error('Data akun dari aplikasi tidak valid. Coba muat ulang.');
        }
        accounts = snapshot.accounts;
        view.render(deriveAccounts(accounts));
        if (source !== 'refresh' || announcement || errorSource === 'refresh') showError('');
        if (announcement) view.status(announcement);
        return true;
      } catch (error) {
        const message = typeof error === 'string' ? error : error && error.message;
        if (source !== 'refresh' || announcement || errorSource !== 'external') {
          showError(message || 'Permintaan gagal. Silakan coba lagi.', source);
        }
        return false;
      } finally {
        busy = false;
        view.setBusy(false);
      }
    }

    return {
      get busy() { return busy; },
      get available() { return available; },
      findAccount(id) { return accounts.find((account) => account.id === id); },
      clearError() { if (available) showError(''); },
      reportExternalError(message) {
        if (typeof message === 'string') showError(message, 'external');
      },
      refresh({ announce = false } = {}) {
        return request('list_accounts', {}, announce ? 'Daftar akun diperbarui.' : '', 'refresh');
      },
      async mutate(action, payload = {}) {
        if (busy || !available || !Object.hasOwn(commands, action)) return false;
        let args = {};
        try {
          if (action !== 'create' && action !== 'closeAll') {
            const account = accounts.find((item) => item.id === payload.id);
            if (!account) throw new Error('Akun tidak ditemukan. Muat ulang daftar akun.');
            args.id = account.id;
          }
          if (action === 'create' || action === 'rename') args.name = validateName(payload.name);
        } catch (error) {
          showError(error.message, 'input');
          return false;
        }
        return request(commands[action], args, announcements[action], 'mutation');
      },
    };
  }

  function mountDashboard(document, window) {
    const byId = (id) => document.getElementById(id);
    const form = byId('account-form');
    const nameInput = byId('account-name');
    const activeList = byId('account-list');
    const archivedList = byId('archived-list');
    const showArchived = byId('show-archived');
    const renameDialog = byId('rename-dialog');
    const archiveDialog = byId('archive-dialog');
    const renameInput = byId('rename-name');
    let available = false;
    let busy = false;
    let openCount = 0;
    let rowFocus = null;
    let dialogContext = null;

    function element(tag, className, text) {
      const node = document.createElement(tag);
      if (className) node.className = className;
      if (text !== undefined) node.textContent = text;
      return node;
    }

    // A modal makes the page behind it inert; keep its errors inside the dialog too.
    const dialogErrors = [renameDialog, archiveDialog].map((dialog) => {
      const error = element('p');
      error.setAttribute('role', 'alert');
      error.hidden = true;
      dialog.querySelector('form').append(error);
      return { dialog, error };
    });

    function actionButton(account, action, label, style) {
      const button = element('button', `button ${style}`, label);
      button.type = 'button';
      button.dataset.action = action;
      button.dataset.id = account.id;
      button.setAttribute('aria-label', `${label}: ${account.name}`);
      button.disabled = busy || !available || (action === 'close' && !account.isOpen);
      return button;
    }

    function accountRow(account) {
      const row = element('li', 'account-item');
      const initials = account.name.trim().split(/\s+/u).slice(0, 2)
        .map((word) => Array.from(word)[0] || '').join('').toLocaleUpperCase('id-ID');
      const avatar = element('span', 'account-avatar', initials);
      avatar.setAttribute('aria-hidden', 'true');
      const main = element('div', 'account-main');
      main.append(element('h3', 'account-name', account.name),
        element('p', 'account-detail', 'Sesi tersimpan terpisah'));
      const state = element('span', 'account-state', account.isOpen ? 'Jendela terbuka' : 'Tertutup');
      state.dataset.open = String(account.isOpen);
      const actions = element('div', 'account-actions');
      if (account.archived) {
        actions.append(actionButton(account, 'restore', 'Pulihkan', 'secondary'));
      } else {
        actions.append(
          actionButton(account, 'open', account.isOpen ? 'Fokuskan' : 'Buka Muse', 'primary'),
          actionButton(account, 'close', 'Tutup', 'secondary'),
          actionButton(account, 'rename', 'Ubah nama', 'quiet'),
          actionButton(account, 'archive', 'Arsipkan', 'quiet'),
        );
      }
      row.append(avatar, main, state, actions);
      return row;
    }

    function updateDisabled() {
      byId('add-account').disabled = busy || !available;
      byId('refresh-accounts').disabled = busy || !available;
      byId('close-all').disabled = busy || !available || openCount === 0;
      for (const button of document.querySelectorAll('[data-action]')) {
        const account = controller.findAccount(button.dataset.id);
        button.disabled = busy || !available ||
          (button.dataset.action === 'close' && !account?.isOpen);
      }
      for (const dialog of [renameDialog, archiveDialog]) {
        for (const button of dialog.querySelectorAll('button')) button.disabled = busy || !available;
      }
      form.setAttribute('aria-busy', String(busy));
    }

    const view = {
      setAvailable(value) { available = value; },
      setBusy(value) {
        if (value) {
          const focused = document.activeElement;
          rowFocus = focused?.dataset.action
            ? { id: focused.dataset.id, action: focused.dataset.action } : null;
        }
        busy = value;
        updateDisabled();
        if (!value && rowFocus && !renameDialog.open && !archiveDialog.open &&
            (!document.activeElement || document.activeElement === document.body)) {
          const target = Array.from(document.querySelectorAll('[data-action]')).find((button) =>
            button.dataset.id === rowFocus.id && button.dataset.action === rowFocus.action);
          if (target && !target.disabled) target.focus();
          else nameInput.focus();
        }
        if (!value) rowFocus = null;
      },
      render(model) {
        openCount = model.openCount;
        activeList.replaceChildren(...model.active.map(accountRow));
        archivedList.replaceChildren(...model.archived.map(accountRow));
        byId('account-count').textContent = `${model.active.length} akun aktif · ${openCount} jendela terbuka`;
        const empty = byId('empty-state');
        empty.textContent = 'Belum ada akun aktif. Tambahkan akun baru atau tampilkan arsip untuk memulihkan akun.';
        empty.hidden = model.active.length !== 0;
        byId('archived-section').hidden = !showArchived.checked;
      },
      error(message) {
        const error = byId('error');
        error.textContent = message;
        error.hidden = !message;
        for (const entry of dialogErrors) {
          entry.error.textContent = entry.dialog.open ? message : '';
          entry.error.hidden = !entry.dialog.open || !message;
        }
      },
      status(message) { byId('status').textContent = message; },
    };
    const invoke = window.__TAURI__?.core?.invoke;
    const controller = createDashboard({ invoke, view });
    updateDisabled();
    window.addEventListener('muse-hub-error', (event) => {
      controller.reportExternalError(event.detail);
    });

    function finishDialog(dialog) {
      const trigger = dialogContext?.trigger;
      dialogContext = null;
      dialog.close();
      if (trigger?.isConnected && !trigger.disabled) trigger.focus();
      else nameInput.focus();
    }

    function handleAction(event) {
      const trigger = event.target.closest('button[data-action]');
      if (!trigger || trigger.disabled || controller.busy) return;
      const { action, id } = trigger.dataset;
      const account = controller.findAccount(id);
      if (!account) return;
      controller.clearError();
      if (action === 'rename' || action === 'archive') {
        dialogContext = { id, trigger };
        if (action === 'rename') {
          renameInput.value = account.name;
          renameInput.setCustomValidity('');
          renameDialog.showModal();
          renameInput.focus();
          renameInput.select();
        } else {
          byId('archive-description').textContent =
            `Arsipkan “${account.name}”? Jendela akun akan ditutup. Sesi tidak dihapus dan akun dapat dipulihkan dari arsip.`;
          archiveDialog.showModal();
        }
      } else {
        void controller.mutate(action, { id });
      }
    }
    activeList.addEventListener('click', handleAction);
    archivedList.addEventListener('click', handleAction);
    form.addEventListener('submit', async (event) => {
      event.preventDefault();
      const submittedName = nameInput.value;
      if (await controller.mutate('create', { name: submittedName })) {
        if (nameInput.value === submittedName) nameInput.value = '';
        nameInput.focus();
      }
    });
    byId('rename-form').addEventListener('submit', async (event) => {
      event.preventDefault();
      if (!dialogContext) return;
      if (await controller.mutate('rename', { id: dialogContext.id, name: renameInput.value })) {
        finishDialog(renameDialog);
      }
    });
    byId('archive-form').addEventListener('submit', async (event) => {
      event.preventDefault();
      if (!dialogContext) return;
      if (await controller.mutate('archive', { id: dialogContext.id })) finishDialog(archiveDialog);
    });
    for (const [dialog, cancelId] of [[renameDialog, 'cancel-rename'], [archiveDialog, 'cancel-archive']]) {
      byId(cancelId).addEventListener('click', () => {
        if (!controller.busy) finishDialog(dialog);
      });
      dialog.addEventListener('cancel', (event) => {
        event.preventDefault();
        if (!controller.busy) finishDialog(dialog);
      });
    }
    for (const input of [nameInput, renameInput]) {
      input.addEventListener('invalid', () => {
        if (input.validity.valueMissing) input.setCustomValidity('Masukkan nama akun.');
      });
      input.addEventListener('input', () => {
        input.setCustomValidity('');
        controller.clearError();
      });
    }
    showArchived.addEventListener('change', () => {
      byId('archived-section').hidden = !showArchived.checked;
    });
    byId('refresh-accounts').addEventListener('click', () => controller.refresh({ announce: true }));
    byId('close-all').addEventListener('click', () => controller.mutate('closeAll'));

    let timer = null;
    let disposed = false;
    function schedulePoll() {
      if (timer !== null) window.clearTimeout(timer);
      timer = null;
      if (disposed || document.visibilityState === 'hidden' || !controller.available) return;
      timer = window.setTimeout(async () => {
        timer = null;
        await controller.refresh();
        schedulePoll();
      }, 2000);
    }
    function refreshVisible() {
      if (disposed || document.visibilityState === 'hidden') return;
      void controller.refresh();
      schedulePoll();
    }
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'hidden') schedulePoll();
      else refreshVisible();
    });
    window.addEventListener('focus', refreshVisible);
    window.addEventListener('pagehide', () => {
      disposed = true;
      if (timer !== null) window.clearTimeout(timer);
    });
    void controller.refresh({ announce: true });
    schedulePoll();
    return controller;
  }

  if (typeof module === 'object' && module.exports) {
    module.exports = { validateName, deriveAccounts, createDashboard, mountDashboard };
  } else if (root.document) {
    mountDashboard(root.document, root);
  }
})(typeof window === 'undefined' ? globalThis : window);
