// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  function resolve(copy, key) {
    if (!copy || typeof key !== 'string' || !key) return '';
    const value = key.split('.').reduce((current, part) => {
      if (current === undefined || current === null) return undefined;
      return current[part];
    }, copy);
    return value === undefined || value === null ? '' : String(value);
  }

  function applyCopy(root, copy) {
    if (!root || typeof root.querySelectorAll !== 'function') return;
    root.querySelectorAll('[data-copy]').forEach((el) => {
      el.textContent = resolve(copy, el.dataset.copy);
    });
    root.querySelectorAll('[data-copy-attr]').forEach((el) => {
      const assignments = String(el.dataset.copyAttr || '')
        .split(';')
        .map((part) => part.trim())
        .filter(Boolean);
      assignments.forEach((assignment) => {
        const separator = assignment.indexOf(':');
        if (separator <= 0) return;
        const attr = assignment.slice(0, separator).trim();
        const key = assignment.slice(separator + 1).trim();
        if (!attr || !key || typeof el.setAttribute !== 'function') return;
        el.setAttribute(attr, resolve(copy, key));
      });
    });
  }

  // The shared focus helpers (static/focus.js), loaded before this file.
  const { setBusy, isBusy, isShown, refocus } = global.SolFocus;

  function findById(root, id) {
    if (!root) return null;
    if (typeof root.getElementById === 'function') {
      return root.getElementById(id);
    }
    if (typeof root.querySelector === 'function') {
      return root.querySelector(`#${id}`);
    }
    return null;
  }

  function initPairingCeremony(options = {}) {
    const documentRef = options.document || global.document;
    const root = findById(documentRef, 'link-workspace-root');
    const dialog = findById(documentRef, 'link-pairing-dialog');
    // A view on the view contract passes its own hooks, so everything the
    // ceremony adds outside its markup goes when the view goes. Bare calls use
    // the page's own.
    const fetchFn = typeof options.fetch === 'function' ? options.fetch : global.fetch;
    const listenFor = typeof options.on === 'function'
      ? options.on
      : (target, type, fn) => target.addEventListener(type, fn);
    const timers = {
      setTimeout: options.setTimeout || ((fn, ms) => global.setTimeout(fn, ms)),
      clearTimeout: options.clearTimeout || ((id) => global.clearTimeout(id)),
      setInterval: options.setInterval || (typeof global.setInterval === 'function' ? (fn, ms) => global.setInterval(fn, ms) : null),
      clearInterval: options.clearInterval || ((id) => global.clearInterval?.(id)),
    };
    const listenLive = () => (typeof options.listen === 'function'
      ? options.listen
      : (global.appEvents && typeof global.appEvents.listen === 'function'
        ? (tract, fn) => global.appEvents.listen(tract, fn)
        : null));
    let disposed = false;
    if (!root || !dialog || typeof fetchFn !== 'function') return null;

    const elements = {
      starting: findById(documentRef, 'link-pairing-starting'),
      material: findById(documentRef, 'link-pairing-material'),
      expired: findById(documentRef, 'link-pairing-expired'),
      unavailable: findById(documentRef, 'link-pairing-unavailable'),
      windowClosed: findById(documentRef, 'link-pairing-window-closed'),
      complete: findById(documentRef, 'link-pairing-complete'),
      label: findById(documentRef, 'link-device-label'),
      labelRow: findById(documentRef, 'link-pairing-label-row'),
      networkLine: findById(documentRef, 'link-pairing-network-line'),
      addresses: findById(documentRef, 'link-pairing-addresses'),
      addressesList: findById(documentRef, 'link-pairing-addresses-list'),
      fingerprint: findById(documentRef, 'link-pairing-fingerprint'),
      linkValue: findById(documentRef, 'link-pairing-link-value'),
      qr: findById(documentRef, 'link-pairing-qr'),
      check: findById(documentRef, 'link-pairing-check'),
      successHeading: findById(documentRef, 'link-pairing-success-heading'),
      successVerify: findById(documentRef, 'link-pairing-success-verify'),
      remove: findById(documentRef, 'link-pairing-remove'),
      removeResult: findById(documentRef, 'link-pairing-remove-result'),
    };
    // What's joining decides the method shown: a phone scans, a computer
    // pastes the link. The link is the same.
    const DEVICE_TYPES = ['phone', 'computer'];
    const typeButtons = Object.fromEntries(DEVICE_TYPES.map((type) => [type, findById(documentRef, `link-pairing-type-${type}`)]));
    const typeBlocks = Object.fromEntries(DEVICE_TYPES.map((type) => [type, findById(documentRef, `link-pairing-for-${type}`)]));
    if ([...Object.values(typeButtons), ...Object.values(typeBlocks)].some((element) => !element)) return null;
    if (Object.values(elements).some((element) => !element)) return null;

    const ceremony = {
      generation: 0,
      state: 'idle',
      material: null,
      timer: null,
      tick: null,
      deadline: 0,
      deviceType: DEVICE_TYPES.includes(options.deviceType) ? options.deviceType : 'phone',
      previousDeviceType: null,
      pairedDevice: null,
      unsubscribe: null,
      openerSelector: '[data-pairing-action="open"]',
      // A link for the solstone app on this computer, asked for when the
      // journal is closed to devices on the network.
      sameMachine: false,
      // Default to an invitation older apps can open during store rollout.
      linkChoice: 'default',
      checking: null,
    };

    function copy(key) {
      return resolve(typeof options.copy === 'function' ? options.copy() : global.LinkCopy, key);
    }

    function prefix() {
      return global.location?.pathname?.startsWith('/app/link') ? '/app/link' : '/app/network';
    }

    function now() {
      return typeof options.now === 'function' ? options.now() : Date.now();
    }

    function clearTimer() {
      if (ceremony.timer !== null) {
        timers.clearTimeout(ceremony.timer);
        ceremony.timer = null;
      }
      if (ceremony.tick !== null) {
        timers.clearInterval(ceremony.tick);
        ceremony.tick = null;
      }
    }

    function clearSubscription() {
      if (typeof ceremony.unsubscribe === 'function') ceremony.unsubscribe();
      ceremony.unsubscribe = null;
    }

    function invitation(action, id) {
      return fetchFn(`${prefix()}/pair-start`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', accept: 'application/json' },
        body: JSON.stringify({ invitation: action, window: id }),
      });
    }

    function clearCode() {
      elements.linkValue.textContent = '';
      elements.qr.innerHTML = '';
      if (ceremony.material) ceremony.material.pair_link = '';
    }

    async function endInvitation(id) {
      try {
        const response = await invitation('close', id);
        const body = await responseBody(response);
        if (response.ok && body?.present === false) return true;
      } catch (_error) {
        // The link might still be usable. Do not start another ceremony.
      }
      return false;
    }

    async function finishWindow(next) {
      const generation = ceremony.generation;
      const id = ceremony.material?.window;
      if (!id || ceremony.closing) return;
      ceremony.closing = true;
      clearTimer();
      clearCode();
      displayState('starting');
      const closed = await endInvitation(id);
      ceremony.closing = false;
      if (generation !== ceremony.generation) return;
      if (closed) {
        ceremony.material = null;
        next();
      } else {
        ceremony.retryClose = next;
        renderUnavailable(null, null);
        displayState('unavailable');
        showPart('close-failed', true);
        const failure = elements.unavailable.querySelector("p");
        if (failure) failure.hidden = true;
      }
    }

    function discardMaterial() {
      clearCode();
      ceremony.material = null;
      ceremony.retryClose = null;
      showPart('close-failed', false);
    }

    function showPart(name, visible) {
      const part = findById(documentRef, `link-pairing-${name}`);
      if (part) part.hidden = !visible;
    }

    function startGeneration() {
      ceremony.generation += 1;
      clearTimer();
      clearSubscription();
      discardMaterial();
      ceremony.pairedDevice = null;
      ceremony.localNetworkClosedRecovery = false;
      return ceremony.generation;
    }

    function selectType(type) {
      if (!DEVICE_TYPES.includes(type)) return;
      ceremony.deviceType = type;
      for (const candidate of DEVICE_TYPES) {
        typeBlocks[candidate].hidden = candidate !== type;
        typeButtons[candidate].setAttribute('aria-pressed', String(candidate === type));
      }
      dialog.dataset.pairingDeviceType = type;
    }

    // Where focus goes when a swap takes away the part that held it.
    function landingFor(next, recovery) {
      const title = findById(documentRef, 'link-pairing-dialog-title');
      const close = dialog.querySelector('.modal-close');
      if (next === 'complete') return [elements.successHeading, title, close];
      if (next === 'unavailable' && recovery === 'window-closed') {
        return [elements.windowClosed.querySelector('button'), title, close];
      }
      if (next === 'unavailable') {
        return [elements.unavailable.querySelector('p'), ...elements.unavailable.querySelectorAll('button'), title, close];
      }
      if (next === 'expired') return [elements.expired.querySelector('button'), title, close];
      return [title, close];
    }

    function displayState(next, recovery = '') {
      const held = !dialog.hidden && dialog.contains(documentRef.activeElement);
      ceremony.state = next;
      if (next !== 'unavailable' || recovery === 'window-closed') {
        ceremony.localNetworkClosedRecovery = false;
      }
      elements.starting.hidden = next !== 'starting';
      elements.material.hidden = next !== 'material';
      elements.expired.hidden = next !== 'expired';
      elements.unavailable.hidden = next !== 'unavailable' || recovery === 'window-closed';
      elements.windowClosed.hidden = next !== 'unavailable' || recovery !== 'window-closed';
      elements.complete.hidden = next !== 'complete';
      elements.check.hidden = next !== 'material';
      if (next !== 'material') setCheckBusy(false);
      dialog.dataset.pairingState = next;
      // Closing and leaving move focus their own way.
      if (next !== 'idle') refocus(documentRef, held, landingFor(next, recovery));
    }

    function setCheckBusy(busy) {
      setBusy(elements.check, busy);
    }

    function formatExpiry(value) {
      const seconds = Math.max(0, Math.ceil(value));
      return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
    }

    function renderCode(pairLink) {
      const qr = global.qrcode(0, 'M');
      const split = pairLink.indexOf('#');
      const prefixPart = split >= 0 ? pairLink.slice(0, split + 1) : pairLink;
      const payloadPart = split >= 0 ? pairLink.slice(split + 1) : '';
      qr.addData(prefixPart, 'Byte');
      qr.addData(payloadPart, 'Alphanumeric');
      qr.make();
      elements.qr.innerHTML = qr.createSvgTag({
        cellSize: 8,
        margin: 2,
        title: global.JournalI18n.render('journal.window.network.title.pair.qr'),
        alt: global.JournalI18n.render('journal.window.network.delivery.pair.image'),
      });
      elements.qr.querySelector('svg')?.setAttribute('data-module-count', qr.getModuleCount());
    }

    function validMaterial(body, keyed) {
      return Boolean(
        body
        && typeof body === 'object'
        && !Array.isArray(body)
        && (keyed
          ? typeof body.window === 'string' && /^[0-9a-f]{32}$/.test(body.window)
          : typeof body.nonce === 'string' && body.nonce.trim())
        && typeof body.pair_link === 'string'
        && body.pair_link
        && typeof body.ca_fingerprint === 'string'
        && body.ca_fingerprint
        && Number.isFinite(body.expires_in)
        && body.expires_in > 0
        && (body.device_label === undefined || typeof body.device_label === 'string')
        && typeof body.home_address_is_public === 'boolean'
        && (body.relay === undefined || typeof body.relay === 'boolean')
        && typeof global.qrcode === 'function'
      );
    }

    function renderMaterial(body) {
      const label = typeof body.device_label === 'string' ? body.device_label.trim() : '';
      elements.label.textContent = label;
      elements.labelRow.hidden = !label;
      renderNetworkLine(body.expires_in);
      renderAddresses(Array.isArray(body.link_addresses) ? body.link_addresses : []);
      elements.fingerprint.textContent = body.ca_fingerprint;
      elements.linkValue.textContent = body.pair_link;
      renderCode(body.pair_link);
    }

    function networkLineKey() {
      const body = ceremony.material;
      if (ceremony.sameMachine) return 'journal.window.network.pair.this.computer.expiry';
      if (body?.relay === true) return 'journal.window.network.pair.relay.expiry';
      if (body?.home_address_is_public) return 'journal.window.network.pair.public.address.expiry';
      return options.freePrivateNetwork?.() === true
        ? 'journal.window.network.free.pair.network.expiry'
        : 'journal.window.network.pair.network.expiry';
    }

    function renderNetworkLine(seconds) {
      elements.networkLine.textContent = global.JournalI18n.render(networkLineKey(), [['remaining_time', formatExpiry(seconds)]]);
    }

    // Only a direct link encodes addresses; a relay link's list is empty and
    // the line stays hidden.
    function renderAddresses(addresses) {
      elements.addressesList.innerHTML = '';
      const shown = addresses.filter((address) => typeof address === 'string' && address);
      for (const address of shown) {
        const item = documentRef.createElement('li');
        item.textContent = address;
        elements.addressesList.appendChild(item);
      }
      elements.addresses.hidden = shown.length === 0;
    }

    function renderCompletion() {
      // The device names itself when it pairs; the owner can rename it under
      // devices.
      const label = ceremony.pairedDevice?.display_label?.trim()
        || ceremony.material?.device_label?.trim()
        || '';
      elements.successHeading.textContent = label
        ? global.JournalI18n.render('journal.window.network.pair.success.named.device', [['device_name', label]])
        : copy('SUCCESS_HEADING_UNNAMED');
      // Older apps do not report the device’s answer. On this computer only some
      // solstone apps ask at all, so that note is conditional.
      let verifyNote = 'SUCCESS_VERIFY_NOTE';
      if (ceremony.sameMachine) verifyNote = 'SUCCESS_VERIFY_NOTE_THIS_COMPUTER';
      else if (ceremony.material?.relay === true) verifyNote = 'SUCCESS_VERIFY_NOTE_ANYWHERE';
      elements.successVerify.hidden = ceremony.keyedCompletion;
      elements.successVerify.textContent = copy(verifyNote);
      elements.successHeading.hidden = false;
      elements.remove.hidden = !ceremony.pairedDevice?.cid;
      setBusy(elements.remove, false);
      elements.removeResult.hidden = true;
      elements.removeResult.textContent = '';
    }

    function pairedDeviceFrom(body) {
      const device = body?.device;
      if (!device || typeof device !== 'object' || typeof device.cid !== 'string' || !device.cid) return null;
      return { cid: device.cid, display_label: typeof device.display_label === 'string' ? device.display_label : '' };
    }

    async function removePairedDevice() {
      const cid = ceremony.pairedDevice?.cid;
      if (!cid || isBusy(elements.remove)) return;
      const generation = ceremony.generation;
      const held = documentRef.activeElement === elements.remove;
      setBusy(elements.remove, true);
      let removed = false;
      try {
        const response = await fetchFn(`${prefix()}/api/clients/${encodeURIComponent(cid)}`, { method: 'DELETE' });
        removed = response.ok;
      } catch (_error) {
        removed = false;
      }
      if (generation !== ceremony.generation || ceremony.state !== 'complete') return;
      elements.remove.hidden = removed;
      setBusy(elements.remove, false);
      // Unpaired: the heading and the note describe a device that can no longer reach it.
      elements.successHeading.hidden = removed;
      elements.successVerify.hidden = removed || ceremony.keyedCompletion;
      elements.removeResult.textContent = copy(removed ? 'SUCCESS_REMOVED' : 'SUCCESS_REMOVE_FAIL');
      elements.removeResult.hidden = false;
      // Unpaired, the button goes: the line saying so takes focus.
      refocus(documentRef, held, [elements.remove, elements.removeResult, findById(documentRef, 'link-pairing-dialog-title')]);
      if (removed) options.onDeviceRemoved?.();
    }

    function renderUnavailable(response, body) {
      const p = elements.unavailable.querySelector('p');
      if (p) p.hidden = false;
      const regenBtn = elements.unavailable.querySelector('[data-pairing-action="regenerate"]');
      const repairBtn = elements.unavailable.querySelector('[data-pairing-action="private-link-repair"]');
      const disableBtn = elements.unavailable.querySelector('[data-pairing-action="private-link-disable"]');
      const localNetworkBtn = elements.unavailable.querySelector('[data-pairing-action="local-network-open"]');
      const thisComputerBtn = elements.unavailable.querySelector('[data-pairing-action="this-computer"]');

      const status = response?.status;
      const detail = body?.detail;
      const reasonCode = body?.reason_code;
      const isLocalNetworkClosed = status === 409 && reasonCode === 'local_network_closed';
      ceremony.localNetworkClosedRecovery = isLocalNetworkClosed;

      let bodyCopyKey = 'PAIR_START_FAIL_BODY';
      let showRegen = true;
      let regenCopyKey = 'PRIVATE_LINK_RETRY_CTA';
      let showRepair = false;
      let showDisable = false;
      let showLocalNetwork = false;
      let repairCopyKey = 'SPL_NOT_ENROLLED_REPAIR_CTA';

      if (status === 403) {
        bodyCopyKey = 'PAIR_START_PAIRED_DEVICE_BODY';
        showRegen = false;
      } else if (
        status === 400
        && (body?.refusal_code === 'no_local_address'
          || detail === 'no usable local address is available for pairing')
      ) {
        bodyCopyKey = 'PAIR_ERROR_BODY';
        showRegen = true;
        regenCopyKey = 'CHECK_AGAIN_LABEL';
      } else if (status === 400 && reasonCode === 'pairing_key_invalid') {
        bodyCopyKey = 'PAIR_START_FAIL_BODY';
        showRegen = true;
        regenCopyKey = 'PRIVATE_LINK_RETRY_CTA';
      } else if (
        status === 503
        && (reasonCode === 'relay_pairing_unavailable' || reasonCode === 'relay_pairing_registration_refused')
      ) {
        bodyCopyKey = 'PRIVATE_LINK_NEEDS_REPAIR';
        showRegen = false;
        showRepair = true;
        showDisable = true;
      } else if (isLocalNetworkClosed) {
        const canChange = options.canChangeLocalNetwork?.() === true;
        bodyCopyKey = !canChange
          ? 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY'
          : (options.canPairThisComputer?.() === true
            ? 'PAIR_LOCAL_NETWORK_CLOSED_BODY'
            : 'PAIR_LOCAL_NETWORK_CLOSED_WITHOUT_LOCAL_BODY');
        showRegen = false;
        showLocalNetwork = canChange;
        showRepair = true;
        repairCopyKey = 'MODE_HOSTED_SETUP_CTA';
      } else if (status === 504) {
        bodyCopyKey = 'PRIVATE_LINK_TIMEOUT_BODY';
        showRegen = true;
        regenCopyKey = 'PRIVATE_LINK_RETRY_CTA';
      } else {
        bodyCopyKey = 'PAIR_START_FAIL_BODY';
        showRegen = true;
        regenCopyKey = 'PRIVATE_LINK_RETRY_CTA';
      }

      const freeMode = options.freePrivateNetwork?.() === true;
      if (p) {
        p.setAttribute('data-copy', bodyCopyKey);
        // Say what opening involves before the owner chooses it: on Windows
        // the system may ask too, and an administrator may have to allow it.
        const windowsNote = showLocalNetwork && options.windowsAsks?.() ? copy('LOCAL_NETWORK_WINDOWS_ASKS_NOTE') : '';
        const baseBody = isLocalNetworkClosed && freeMode && global.JournalI18n?.render
          ? global.JournalI18n.render('journal.window.network.free.pair.local.closed.body')
          : copy(bodyCopyKey);
        p.textContent = [baseBody, windowsNote].filter(Boolean).join(' ');
      }
      if (regenBtn) {
        regenBtn.hidden = !showRegen;
        regenBtn.setAttribute('data-copy', regenCopyKey);
        regenBtn.textContent = copy(regenCopyKey);
      }
      if (repairBtn) {
        repairBtn.hidden = !showRepair;
        repairBtn.setAttribute('data-copy', repairCopyKey);
        repairBtn.textContent = isLocalNetworkClosed && freeMode && global.JournalI18n?.render
          ? global.JournalI18n.render('journal.window.network.free.turnon.cta')
          : copy(repairCopyKey);
      }
      if (localNetworkBtn) {
        localNetworkBtn.hidden = !showLocalNetwork;
        localNetworkBtn.textContent = copy('LOCAL_NETWORK_OPEN_CTA');
      }
      if (thisComputerBtn) {
        thisComputerBtn.hidden = !showLocalNetwork || options.canPairThisComputer?.() !== true;
        thisComputerBtn.textContent = copy('PAIR_THIS_COMPUTER_CTA');
      }
      if (disableBtn) {
        disableBtn.hidden = !showDisable;
        disableBtn.setAttribute('data-copy', 'PRIVATE_LINK_DISABLE_CTA');
        disableBtn.textContent = copy('PRIVATE_LINK_DISABLE_CTA');
      }
      return isLocalNetworkClosed;
    }

    function refreshLocalNetworkRecovery() {
      if (disposed || dialog.hidden || ceremony.state !== 'unavailable' || !ceremony.localNetworkClosedRecovery) return;
      renderUnavailable({ status: 409 }, { reason_code: 'local_network_closed' });
    }

    function openRecovery(kind, response = null, body = null) {
      clearTimer();
      clearSubscription();
      if (ceremony.material?.window) clearCode();
      else discardMaterial();
      let shouldRefreshLocalNetwork = false;
      if (kind === 'unavailable') {
        shouldRefreshLocalNetwork = renderUnavailable(response, body);
      }
      displayState('unavailable', kind);
      if (shouldRefreshLocalNetwork) {
        options.onLocalNetworkClosed?.();
      }
    }

    async function responseBody(response) {
      try {
        return await response.json();
      } catch (_error) {
        return null;
      }
    }

    function armExpiry(generation, seconds) {
      ceremony.deadline = now() + seconds * 1000;
      // The line counts down while the dialog is open; the timeout below is
      // what actually ends the code.
      if (timers.setInterval) {
        ceremony.tick = timers.setInterval(() => {
          if (generation !== ceremony.generation || ceremony.state !== 'material') return;
          if (ceremony.material?.window) checkCurrentNonce(generation);
          renderNetworkLine(Math.max(0, (ceremony.deadline - now()) / 1000));
        }, 1000);
      }
      ceremony.timer = timers.setTimeout(() => {
        if (generation !== ceremony.generation || ceremony.state !== 'material') return;
        clearTimer();
        clearSubscription();
        discardMaterial();
        displayState('expired');
      }, seconds * 1000);
    }

    function listenForCompletion(generation) {
      const listen = listenLive();
      if (!listen) return;
      ceremony.unsubscribe = listen('link', () => {
        if (generation !== ceremony.generation || ceremony.state !== 'material') return;
        checkCurrentNonce(generation);
      });
    }

    async function checkCurrentNonce(generation = ceremony.generation, reportBusy = false) {
      const nonce = ceremony.material?.nonce;
      const id = ceremony.material?.window;
      if ((!nonce && !id) || generation !== ceremony.generation || ceremony.state !== 'material') return;
      if (id && ceremony.checking === generation) return;
      if (id) ceremony.checking = generation;
      if (reportBusy) setCheckBusy(true);
      let response;
      let body;
      try {
        response = id ? await invitation('check', id) : await fetchFn(`${prefix()}/api/pair/nonce-status?nonce=${encodeURIComponent(nonce)}`, {
          headers: { accept: 'application/json' },
        });
        body = await responseBody(response);
      } catch (_error) {
        if (generation !== ceremony.generation || ceremony.state !== 'material') return;
        openRecovery('unavailable');
        return;
      } finally {
        if (ceremony.checking === generation) ceremony.checking = null;
        if (reportBusy && generation === ceremony.generation && ceremony.state === 'material') {
          setCheckBusy(false);
        }
      }
      if (generation !== ceremony.generation || ceremony.state !== 'material') return;
      if (!response.ok || !body || typeof body.present !== 'boolean' || typeof body.used !== 'boolean') {
        openRecovery('unavailable', response, body);
        return;
      }
      if (body.used) {
        clearTimer();
        clearSubscription();
        ceremony.keyedCompletion = Boolean(id);
        if (id) delete ceremony.material.window;
        ceremony.pairedDevice = pairedDeviceFrom(body);
        clearCode();
        renderCompletion();
        displayState('complete');
      } else if (!body.present) {
        clearTimer();
        clearSubscription();
        discardMaterial();
        openRecovery('window-closed');
      } else if (id && body.pending) {
        clearCode();
        showPart('code', false);
        showPart('compare', true);
      }
    }

    async function requestMaterial(generation) {
      displayState('starting');
      const choice = options.keyedPairing && !ceremony.sameMachine;
      const keyed = choice && ceremony.linkChoice === 'updated';
      let response;
      let body;
      try {
        response = keyed ? await invitation('open') : await fetchFn(`${prefix()}/pair-start`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', accept: 'application/json' },
          body: JSON.stringify(ceremony.sameMachine ? { same_machine: true } : {}),
        });
        body = await responseBody(response);
      } catch (_error) {
        if (generation !== ceremony.generation) return;
        openRecovery('unavailable');
        return;
      }
      if (generation !== ceremony.generation) {
        if (keyed && body?.window && !await endInvitation(body.window)) {
          options.showToast?.(global.JournalI18n.render('journal.window.network.pair.closewarning'));
        }
        return;
      }
      if (response.status === 410) {
        openRecovery('window-closed');
        return;
      }
      if (keyed && body?.window) ceremony.material = body;
      if (!response.ok || !validMaterial(body, keyed) || (keyed && !options.renderInvitationMark(body.mark))) {
        openRecovery('unavailable', response, body);
        return;
      }
      ceremony.material = body;
      showPart('code', true);
      showPart('compare', false);
      showPart('older', keyed);
      showPart('confirm', keyed);
      showPart('updated', choice && !keyed);
      showPart('older-note', choice && ceremony.linkChoice === 'older');
      const help = findById(documentRef, 'link-pairing-older');
      if (help) help.open = false;
      renderMaterial(body);
      displayState('material');
      armExpiry(generation, body.expires_in);
      if (!keyed) listenForCompletion(generation);
    }

    function setSameMachine(active) {
      ceremony.sameMachine = active;
      const typeChooser = dialog.querySelector('.link-pairing-type');
      if (typeChooser) typeChooser.hidden = active;
      const appFinds = dialog.querySelector('[data-copy="THIS_COMPUTER_APP_FINDS"]');
      if (appFinds) appFinds.hidden = !active;
      const thisComputerStep = dialog.querySelector('[data-copy="THIS_COMPUTER_STEP_1"]');
      if (thisComputerStep) thisComputerStep.hidden = !active;
      const computerStep = dialog.querySelector('[data-copy="COMPUTER_STEP_1"]');
      if (computerStep) computerStep.hidden = active;
      // A journal on windows pairs the solstone app on its own computer, so
      // the linux commands don't apply there.
      const linuxSetup = dialog.querySelector('.link-pairing-linux');
      if (linuxSetup) linuxSetup.hidden = active && options.windowsAsks?.() === true;
    }

    function open(type) {
      options.beforeOpen?.();
      if (!dialog.hidden) return;
      ceremony.linkChoice = 'default';
      setSameMachine(false);
      const targetType = DEVICE_TYPES.includes(type)
        ? type
        : (ceremony.previousDeviceType || ceremony.deviceType);
      ceremony.previousDeviceType = null;
      selectType(targetType);
      const generation = startGeneration();
      dialog.hidden = false;
      global.ConveyModalLayer?.reconcile?.();
      requestMaterial(generation);
    }

    function regenerate() {
      if (dialog.hidden) return;
      if (ceremony.material?.window) return finishWindow(regenerate);
      const generation = startGeneration();
      requestMaterial(generation);
    }

    function restoreOpenerFocus() {
      global.requestAnimationFrame(() => {
        if (disposed) return;
        const opener = root.querySelector(ceremony.openerSelector);
        if (opener && opener.isConnected && typeof opener.focus === 'function') {
          opener.focus();
        } else if (typeof root.focus === 'function') {
          root.focus();
        }
      });
    }

    function close({ restoreFocus = true } = {}) {
      if (ceremony.material?.window) return finishWindow(() => close({ restoreFocus }));
      startGeneration();
      displayState('idle');
      dialog.hidden = true;
      global.ConveyModalLayer?.reconcile?.({ restore: false });
      setSameMachine(false);
      if (ceremony.previousDeviceType) {
        selectType(ceremony.previousDeviceType);
        ceremony.previousDeviceType = null;
      }
      if (restoreFocus) restoreOpenerFocus();
    }

    async function copyLink() {
      const value = ceremony.material?.pair_link;
      if (!value) return;
      let copied = false;
      try {
        copied = Boolean(await options.clipboardWriteText?.(value));
      } catch (error) {
        global.logError?.(error, { context: global.JournalI18n.render('journal.window.network.window.explanation.link.pairing.link.clipboard.write.failed') });
      }
      options.showToast?.(copy(copied ? 'PAIR_LINK_COPY_SUCCESS_TOAST' : 'PAIR_LINK_COPY_FAIL_TOAST'));
    }

    root.addEventListener('click', (event) => {
      const control = event.target?.closest?.('[data-pairing-action]');
      if (!control || !root.contains(control)) return;
      const action = control.dataset.pairingAction;
      if (action === 'open') {
        ceremony.openerSelector = control.id ? `#${control.id}` : '[data-pairing-action="open"]';
        open();
      } else if (action === 'close') {
        close();
      } else if (options.keyedPairing && (action === 'older' || action === 'updated')) {
        ceremony.linkChoice = action;
        regenerate();
      } else if (action === 'regenerate') {
        if (ceremony.retryClose) finishWindow(ceremony.retryClose);
        else regenerate();
      } else if (action === 'check') {
        if (!isBusy(control)) checkCurrentNonce(ceremony.generation, true);
      } else if (action === 'copy') {
        copyLink();
      } else if (action === 'type') {
        selectType(control.dataset.pairingType);
      } else if (action === 'remove') {
        removePairedDevice();
      } else if (action === 'private-link-repair') {
        if (typeof options.onPrivateLinkRepair !== 'function') return;
        close();
        options.onPrivateLinkRepair();
      } else if (action === 'this-computer') {
        if (options.canChangeLocalNetwork?.() !== true || options.canPairThisComputer?.() !== true) return;
        if (!ceremony.sameMachine) {
          ceremony.previousDeviceType = ceremony.deviceType;
        }
        setSameMachine(true);
        selectType('computer');
        regenerate();
      } else if (action === 'local-network-open') {
        if (options.canChangeLocalNetwork?.() !== true || typeof options.onLocalNetworkOpen !== 'function') return;
        Promise.resolve(options.onLocalNetworkOpen()).then((opened) => {
          if (opened) {
            regenerate();
          } else {
            ceremony.localNetworkClosedRecovery = false;
            const p = elements.unavailable.querySelector('p');
            if (p) {
              p.setAttribute('data-copy', 'LOCAL_NETWORK_FAILED');
              p.textContent = copy('LOCAL_NETWORK_FAILED');
            }
          }
        });
      } else if (action === 'private-link-disable') {
        if (typeof options.onPrivateLinkDisable !== 'function') return;
        close();
        options.onPrivateLinkDisable();
      }
    });

    listenFor(documentRef, 'keydown', (event) => {
      if (event.key === 'Escape' && !dialog.hidden) {
        event.preventDefault();
        close();
      }
    });

    // The view is going: nothing still out draws, and the code, its clock and
    // its stream subscription end with it. Focus is the next view's.
    function dispose() {
      disposed = true;
      if (ceremony.material?.window) endInvitation(ceremony.material.window);
      startGeneration();
      ceremony.state = 'idle';
      dialog.hidden = true;
      global.ConveyModalLayer?.reconcile?.({ restore: false });
    }

    selectType(ceremony.deviceType);
    return { close, open, dispose, refreshLocalNetworkRecovery };
  }

  // ── delivery vs connection ────────────────────────────────────────────────
  // A paired device carries two independent measurements: whether material is
  // arriving (capture_state / last_accepted_ingest_at) and whether a heartbeat
  // is fresh (state / last_seen_at). The card leads with delivery, because that
  // is what the owner is asking about; the heartbeat is a secondary line.
  const DELIVERY_GROUP_ORDER = ['failing', 'adding', 'recent', 'quiet', 'never', 'unknown'];
  const DELIVERY_GROUP_LABELS = {
    failing: global.JournalI18n.render('journal.window.network.delivery.group.labels.failing.not.adding.right.now'),
    adding: global.JournalI18n.render('journal.window.network.delivery.group.labels.adding.adding.to.your.journal.now'),
    recent: global.JournalI18n.render('journal.window.network.delivery.group.labels.recent.added.recently'),
    quiet: global.JournalI18n.render('journal.window.network.delivery.group.labels.quiet.quiet.for.a.while'),
    never: global.JournalI18n.render('journal.window.network.delivery.group.labels.never.nothing.added.yet'),
    unknown: global.JournalI18n.render('journal.window.network.delivery.group.labels.unknown.delivery.unavailable'),
  };
  const DELIVERY_GROUP_CHIP_CLASS = {
    failing: 'stale',
    adding: 'connected',
    recent: 'neutral',
    quiet: 'neutral',
    never: 'neutral',
    unknown: 'neutral',
  };
  const CONNECTION_LINE_LABELS = {
    connected: global.JournalI18n.render('journal.window.network.connection.line.labels.connected.connected.now'),
    stale: global.JournalI18n.render('journal.window.network.connection.line.labels.stale.connection.not.reporting'),
    disconnected: global.JournalI18n.render('journal.window.network.connection.line.labels.disconnected.not.connected.right.now'),
  };

  function hasSourceAttention(client) {
    const sources = client && client.source_delivery;
    if (!sources || typeof sources !== 'object' || Array.isArray(sources)) return false;
    return Object.values(sources).some((entry) => entry && typeof entry === 'object' && entry.state === 'needs_attention');
  }

  function firstSourceAttentionReason(client) {
    const sources = client && client.source_delivery;
    if (!sources || typeof sources !== 'object' || Array.isArray(sources)) return null;
    for (const entry of Object.values(sources)) {
      if (entry && typeof entry === 'object' && entry.state === 'needs_attention' && entry.ingest_rejection?.reason_code) {
        return entry.ingest_rejection.reason_code;
      }
    }
    return null;
  }

  // A paired device with no upload in under two hours is briefly quiet rather
  // than quiet for a while, matching health.js and status_pane.js.
  const DEVICE_QUIET_GRACE_MS = 2 * 60 * 60 * 1000;

  function effectiveElapsedMs(client, nowMs) {
    if (!client || typeof client !== 'object') return null;
    if (typeof client.capture_elapsed_ms === 'number' && Number.isFinite(client.capture_elapsed_ms) && client.capture_elapsed_ms >= 0) {
      return client.capture_elapsed_ms;
    }
    if (client.clock_skew) return null;
    return elapsedSince(client.last_accepted_ingest_at, nowMs);
  }

  function deliveryGroupFor(client, nowMs) {
    if (!client || typeof client !== 'object') return 'unknown';
    if (client.failing || client.capture_state === 'degraded' || hasSourceAttention(client)) return 'failing';
    if (client.capture_state === 'active') return 'adding';
    if (client.capture_state === 'stale') return 'recent';
    if (client.capture_state === 'unknown') return 'unknown';
    if (!client.last_accepted_ingest_at) return 'never';
    const elapsed = effectiveElapsedMs(client, nowMs);
    return elapsed !== null && elapsed < DEVICE_QUIET_GRACE_MS ? 'recent' : 'quiet';
  }

  function deliveryChipClass(client) {
    return DELIVERY_GROUP_CHIP_CLASS[deliveryGroupFor(client)];
  }

  function elapsedSince(timestamp, nowMs) {
    const parsed = Date.parse(timestamp);
    if (!Number.isFinite(parsed)) return null;
    const now = Number.isFinite(nowMs) ? nowMs : Date.now();
    return Math.max(0, now - parsed);
  }

  function deliveryChipLabel(client, nowMs) {
    const group = deliveryGroupFor(client, nowMs);
    if (group === 'failing') return global.JournalI18n.render('journal.window.network.delivery.failing');
    if (group === 'adding') return global.JournalI18n.render('journal.window.network.delivery.adding');
    if (group === 'never') return global.JournalI18n.render('journal.window.network.delivery.never');
    if (group === 'unknown') return global.JournalI18n.render('journal.window.network.delivery.unknown');
    const elapsed = effectiveElapsedMs(client, nowMs);
    return elapsed === null ? global.JournalI18n.render('journal.window.network.delivery.earlier') : global.JournalI18n.render('journal.window.health.device.activity.last.added', [['age', global.relativeTime(elapsed, 'journal.window.shared.status.pane.age.elapsed')]]);
  }

  function connectionLineLabel(client) {
    if (!client || typeof client !== 'object') return global.JournalI18n.render('journal.window.network.delivery.connection.unavailable');
    return CONNECTION_LINE_LABELS[client.state] || global.JournalI18n.render('journal.window.network.delivery.connection.unavailable');
  }

  function checkInLabel(client, nowMs) {
    const elapsed = elapsedSince(client.last_seen_at, nowMs);
    return elapsed === null ? global.JournalI18n.render('journal.window.network.delivery.checkin.never')
      : global.relativeTime(elapsed, 'journal.window.shared.status.pane.age.elapsed');
  }

  /// A journal segment key names a day and the second the segment opened. The
  /// disclosure showed only the key (G3-216), which answers "when did this
  /// device last add something?" in a form nobody can read; the readable time
  /// leads and the exact key stays beside it.
  function segmentDisplay(segment) {
    if (!segment || typeof segment !== 'object') return null;
    const day = String(segment.day || '');
    const name = String(segment.name || '');
    const key = day && name ? `${day}/${name}` : day || name;
    if (!/^\d{8}$/.test(day)) return key ? { readable: '', key } : null;
    const at = /^(\d{2})(\d{2})(\d{2})(?:_|$)/.exec(name);
    if (!at || Number(at[1]) > 23 || Number(at[2]) > 59 || Number(at[3]) > 59) {
      return { readable: '', key };
    }
    // The key is the capturing device's own wall clock, not an instant: read
    // it as written (on UTC, so no zone shifts it) in the page's usual form.
    const year = Number(day.slice(0, 4));
    const moment = new Date(Date.UTC(
      year,
      Number(day.slice(4, 6)) - 1,
      Number(day.slice(6, 8)),
      Number(at[1]),
      Number(at[2]),
      Number(at[3]),
    ));
    if (Number.isNaN(moment.getTime())) return { readable: '', key };
    const currentYear = global.JournalClock?.today
      ? Number(global.JournalClock.today().slice(0, 4))
      : new Date().getFullYear();
    const readable = moment.toLocaleString(global.JournalI18n.formatLocale, {
      timeZone: 'UTC',
      year: year === currentYear ? undefined : 'numeric',
      month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit'
    });
    return { readable, key };
  }

  /// Local calendar day of an instant, as the YYYYMMDD key JournalFormat.day reads.
  function dayKeyFor(timestamp) {
    if (!timestamp) return '';
    if (global.JournalClock?.dayKey) {
      const key = global.JournalClock.dayKey(timestamp);
      if (key) return key;
    }
    const value = new Date(timestamp);
    if (Number.isNaN(value.getTime())) return '';
    const month = String(value.getMonth() + 1).padStart(2, '0');
    const day = String(value.getDate()).padStart(2, '0');
    return `${value.getFullYear()}${month}${day}`;
  }

  function parseTimestampMs(timestamp) {
    if (!timestamp) return null;
    const parsed = Date.parse(timestamp);
    return Number.isFinite(parsed) ? parsed : null;
  }

  function compareClientsByRecency(left, right) {
    for (const field of ['last_accepted_ingest_at', 'last_seen_at', 'paired_at']) {
      const a = parseTimestampMs(left?.[field]);
      const b = parseTimestampMs(right?.[field]);
      if (a !== b) {
        if (a === null) return 1;
        if (b === null) return -1;
        return b - a;
      }
    }
    const labelA = String(left?.display_label || left?.cid || '').toLowerCase();
    const labelB = String(right?.display_label || right?.cid || '').toLowerCase();
    return labelA.localeCompare(labelB);
  }

  function groupClientsByDelivery(clients, nowMs) {
    const groups = new Map(DELIVERY_GROUP_ORDER.map((group) => [group, []]));
    for (const client of clients || []) {
      groups.get(deliveryGroupFor(client, nowMs)).push(client);
    }
    return DELIVERY_GROUP_ORDER.filter((group) => groups.get(group).length).map((group) => ({
      group,
      label: DELIVERY_GROUP_LABELS[group],
      clients: groups.get(group).sort(compareClientsByRecency),
    }));
  }

  function createClientLabels({ request, changed }) {
    const editors = new Map();
    function editor(cid) { return editors.get(cid); }
    function receive(clients) {
      const present = new Set(clients.map(row => row.cid));
      for (const cid of editors.keys()) if (!present.has(cid)) editors.delete(cid);
      return clients.map(row => {
        let state = editors.get(row.cid);
        if (!state) {
          state = { row, draft: row.owner_label || '', dirty: false, pending: false, message: '' };
          editors.set(row.cid, state);
        } else {
          if ((state.row.description_revision || 0) > (row.description_revision || 0)) {
            row = { ...row, owner_label: state.row.owner_label, display_label: state.row.display_label,
              disambiguated_label: state.row.disambiguated_label ?? null,
              reported: state.row.reported, description_revision: state.row.description_revision,
              description_updated_at: state.row.description_updated_at };
          }
          state.row = row;
          if (!state.dirty && !state.pending) state.draft = row.owner_label || '';
        }
        return row;
      });
    }
    function input(cid, value) {
      const state = editor(cid);
      if (!state || state.pending) return;
      state.draft = value;
      state.dirty = value !== (state.row.owner_label || '');
      state.message = '';
    }
    function cancel(cid) {
      const state = editor(cid);
      if (!state || state.pending) return;
      state.draft = state.row.owner_label || ''; state.dirty = false; state.message = '';
      changed(cid);
    }
    async function save(cid, clear = false) {
      const state = editor(cid);
      if (!state || state.pending) return;
      const label = clear ? null : state.draft.trim() || null;
      if (label !== null && (new TextEncoder().encode(label).length > 80 || /[\p{Cc}]/u.test(label))) {
        state.message = global.JournalI18n.render('journal.window.network.window.explanation.use.a.shorter.name.without.control'); changed(cid); return;
      }
      state.pending = true;
      state.message = global.JournalI18n.render('journal.window.network.device.label.saving');
      changed(cid);
      try {
        const resource = await request(cid, label);
        if (editors.get(cid) !== state) return;
        if (resource?.protocol_version !== 1 || !Number.isSafeInteger(resource.revision)
            || resource.revision < 0 || typeof resource.display_label !== 'string'
            || !(resource.owner_label === null || typeof resource.owner_label === 'string')) {
          throw new Error('invalid response');
        }
        if (resource.revision >= (state.row.description_revision || 0)) {
          state.row = { ...state.row, owner_label: resource.owner_label, display_label: resource.display_label,
            disambiguated_label: null,
            reported: resource.reported, description_revision: resource.revision,
            description_updated_at: resource.updated_at };
        }
        state.draft = state.row.owner_label || ''; state.dirty = false;
        state.message = global.JournalI18n.render('journal.window.network.device.label.saved');
      } catch (error) {
        if (editors.get(cid) !== state) return;
        if (error?.status === 404) {
          editors.delete(cid); changed(cid); return;
        }
        state.message = error?.status === 400 ? global.JournalI18n.render('journal.window.network.window.explanation.use.a.shorter.name.without.control')
          : global.JournalI18n.render('journal.window.network.window.explanation.couldn.t.confirm.the.save.check');
        state.dirty = true;
      } finally {
        if (editors.get(cid) === state) { state.pending = false; changed(cid); }
      }
    }
    return { receive, editor, input, cancel, save };
  }

  const NetworkRender = {
    createClientLabels,
    applyCopy,
    resolve,
    initPairingCeremony,
    DELIVERY_GROUP_ORDER,
    DELIVERY_GROUP_LABELS,
    deliveryGroupFor,
    firstSourceAttentionReason,
    deliveryChipClass,
    deliveryChipLabel,
    connectionLineLabel,
    checkInLabel,
    segmentDisplay,
    dayKeyFor,
    groupClientsByDelivery,
  };
  global.NetworkRender = NetworkRender;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = NetworkRender;
  }
})(typeof window !== 'undefined' ? window : globalThis);
