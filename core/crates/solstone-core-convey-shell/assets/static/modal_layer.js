// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  // Every modal dialog in the page, the shell's own included: a view's, and
  // the shell's report review and error box, which can open over one another.
  const MANAGED_DIALOG_SELECTOR = '[role="dialog"][aria-modal="true"]';
  const BODY_ACTIVE_CLASS = 'has-managed-dialog';
  const ACTIVE_DIALOG_ATTR = 'data-convey-active-dialog';
  const ACTIVE_HOST_ATTR = 'data-convey-active-dialog-host';
  const FOCUSABLE_SELECTOR = [
    'a[href]',
    'area[href]',
    'button',
    'input',
    'select',
    'textarea',
    'summary',
    'iframe',
    'object',
    'embed',
    'audio[controls]',
    'video[controls]',
    '[contenteditable="true"]',
    '[contenteditable=""]',
    '[tabindex]',
  ].join(',');

  let initialized = false;
  let observer = null;
  let reconcileQueued = false;
  let activeDialog = null;
  let activeHost = null;
  let lastOutsideFocus = null;
  let lastTabWasBackward = false;
  // The control that last had focus inside each open dialog, so a dialog that
  // is uncovered again gets it back. Dropped when the dialog closes.
  const lastInsideFocus = new WeakMap();
  const inertRecords = new Map();
  const temporaryTabIndexDialogs = new Set();

  function bodyElement() {
    if (!document.body) {
      throw new Error('managed modal layer requires document.body');
    }
    return document.body;
  }

  function elementChildren(element) {
    return Array.from(element.children || []);
  }

  function hasHiddenAttribute(element) {
    return Boolean(
      element.hidden
      || (typeof element.hasAttribute === 'function' && element.hasAttribute('hidden'))
    );
  }

  function isInDocumentBody(element) {
    for (let node = element; node; node = node.parentElement) {
      if (node === document.body) return true;
    }
    return false;
  }

  function isRenderedOpen(element) {
    for (let node = element; node; node = node.parentElement) {
      if (hasHiddenAttribute(node)) return false;
      if (node.style && node.style.display === 'none') return false;
      if (global.getComputedStyle(node).display === 'none') return false;
      if (node === document.body) return true;
    }
    return false;
  }

  function isManagedDialog(element) {
    return Boolean(
      element
      && typeof element.matches === 'function'
      && element.matches(MANAGED_DIALOG_SELECTOR)
    );
  }

  function managedDialogs() {
    return Array.from(bodyElement().querySelectorAll(MANAGED_DIALOG_SELECTOR));
  }

  function findActiveDialog() {
    let visibleDialog = null;
    managedDialogs().forEach((dialog) => {
      if (isRenderedOpen(dialog)) {
        // If multiple managed dialogs are visible, the last in document order is
        // active. The shell's own dialogs go to the end of <body> as they open,
        // so for them document order is the order they opened in.
        visibleDialog = dialog;
      }
    });
    return visibleDialog;
  }

  function findActiveHost(dialog) {
    if (global.getComputedStyle(dialog).position !== 'static') {
      return null;
    }
    // Speakers is static inside a positioned backdrop; positioned dialogs need no host.
    for (let node = dialog.parentElement; node && node !== document.body; node = node.parentElement) {
      if (global.getComputedStyle(node).position !== 'static') {
        return node;
      }
    }
    return null;
  }

  function clearMarkers() {
    if (activeDialog) {
      activeDialog.removeAttribute(ACTIVE_DIALOG_ATTR);
    }
    if (activeHost) {
      activeHost.removeAttribute(ACTIVE_HOST_ATTR);
    }
    activeDialog = null;
    activeHost = null;
  }

  function applyMarkers(dialog) {
    if (activeDialog !== dialog) {
      clearMarkers();
    } else if (activeHost) {
      activeHost.removeAttribute(ACTIVE_HOST_ATTR);
      activeHost = null;
    }

    activeDialog = dialog;
    activeHost = findActiveHost(dialog);
    activeDialog.setAttribute(ACTIVE_DIALOG_ATTR, '');
    if (activeHost) {
      activeHost.setAttribute(ACTIVE_HOST_ATTR, '');
    }
  }

  function isElementInert(element) {
    return Boolean(
      element.inert
      || (typeof element.hasAttribute === 'function' && element.hasAttribute('inert'))
    );
  }

  function rememberAndInert(element) {
    if (!inertRecords.has(element)) {
      inertRecords.set(element, { wasInert: isElementInert(element) });
    }
    element.inert = true;
    element.setAttribute('inert', '');
  }

  function restoreInert(element, record) {
    if (record.wasInert) {
      element.inert = true;
      element.setAttribute('inert', '');
      return;
    }
    element.inert = false;
    element.removeAttribute('inert');
  }

  function collectInertSiblings(dialog) {
    const siblings = new Set();
    let branch = dialog;
    for (let parent = dialog.parentElement; parent; parent = parent.parentElement) {
      elementChildren(parent).forEach((child) => {
        if (child !== branch) {
          siblings.add(child);
        }
      });
      if (parent === document.body) {
        return siblings;
      }
      branch = parent;
    }
    return siblings;
  }

  function applyInert(dialog) {
    const desired = dialog ? collectInertSiblings(dialog) : new Set();

    inertRecords.forEach((record, element) => {
      if (!element.isConnected || !desired.has(element)) {
        restoreInert(element, record);
        inertRecords.delete(element);
      }
    });

    desired.forEach((element) => {
      rememberAndInert(element);
    });
  }

  function isInsideManagedDialog(element) {
    for (let node = element; node && node !== document.body; node = node.parentElement) {
      if (isManagedDialog(node)) return true;
    }
    return false;
  }

  function hasInertAncestor(element) {
    for (let node = element; node && node !== document.body; node = node.parentElement) {
      if (isElementInert(node)) return true;
    }
    return false;
  }

  function isDisabled(element) {
    return Boolean(element.disabled || element.getAttribute('aria-disabled') === 'true');
  }

  function hasNegativeTabIndex(element) {
    const value = element.getAttribute('tabindex');
    return value !== null && Number(value) < 0;
  }

  function isFocusableCandidate(element) {
    return Boolean(
      typeof element.focus === 'function'
      && !isDisabled(element)
      && !hasNegativeTabIndex(element)
      && !hasInertAncestor(element)
      && isRenderedOpen(element)
    );
  }

  function focusableCandidates(dialog) {
    return Array.from(dialog.querySelectorAll(FOCUSABLE_SELECTOR))
      .filter(isFocusableCandidate);
  }

  function ensureDialogFocusable(dialog) {
    if (dialog.hasAttribute('tabindex')) return;
    temporaryTabIndexDialogs.add(dialog);
    dialog.setAttribute('tabindex', '-1');
  }

  function restoreDialogTabIndex(keep) {
    temporaryTabIndexDialogs.forEach((dialog) => {
      if (dialog === keep) return;
      dialog.removeAttribute('tabindex');
      temporaryTabIndexDialogs.delete(dialog);
    });
  }

  function focusDialog(dialog, reverse) {
    const candidates = focusableCandidates(dialog);
    const target = reverse ? candidates[candidates.length - 1] : candidates[0];
    if (target) {
      target.focus();
      return;
    }
    ensureDialogFocusable(dialog);
    dialog.focus();
  }

  function shouldWrapFocus(dialog, focused, reverse) {
    if (!focused || !dialog.contains(focused)) return true;
    // A player's own buttons are stops the page can't see, so it can't tell which
    // of them is the last. The browser takes Tab through them and on.
    if (typeof focused.matches === 'function' && focused.matches('audio, video')) return false;
    const candidates = focusableCandidates(dialog);
    if (!candidates.length || focused === dialog) return true;
    return focused === (reverse ? candidates[0] : candidates[candidates.length - 1]);
  }

  function restoreOpener(focusOptions) {
    const opener = lastOutsideFocus;
    if (
      opener
      && opener.isConnected
      && typeof opener.focus === 'function'
      && !isDisabled(opener)
      && !hasInertAncestor(opener)
      && isRenderedOpen(opener)
    ) {
      opener.focus(focusOptions);
    }
  }

  function focusReturning(dialog) {
    const kept = lastInsideFocus.get(dialog);
    if (kept && kept.isConnected && dialog.contains(kept) && isFocusableCandidate(kept)) {
      kept.focus();
      return;
    }
    focusDialog(dialog, false);
  }

  // `restore: false` is for a dialog closed by a move: the move places focus,
  // so the control that opened the dialog doesn't get it back first.
  let reconnecting = false;
  function reconcile(options) {
    const previous = activeDialog;
    const dialog = findActiveDialog();
    // Focus that moves now, for the reconnect dialog alone, isn't the owner going there.
    reconnecting = previous !== dialog && [previous, dialog].some((one) => one?.id === 'reconnect-modal');
    try {
      settleOn(dialog, previous, options);
    } finally {
      reconnecting = false;
    }
  }

  function settleOn(dialog, previousDialog, options) {
    const restore = !(options && options.restore === false);

    if (previousDialog && previousDialog !== dialog && !isRenderedOpen(previousDialog)) {
      lastInsideFocus.delete(previousDialog);
    }

    if (!dialog) {
      bodyElement().classList.remove(BODY_ACTIVE_CLASS);
      clearMarkers();
      applyInert(null);
      restoreDialogTabIndex(null);
      // One that only stopped being a dialog, as a sheet does in a wider window, is still
      // there, and so is what has focus in it.
      const stays = previousDialog?.contains(document.activeElement) && isRenderedOpen(previousDialog);
      if (previousDialog && restore && !stays) {
        // The reconnect layer comes and goes by itself, over whatever was being
        // read, and what last had focus can be a long way from there. Focus goes
        // back to it and the page stays put.
        restoreOpener(previousDialog.id === 'reconnect-modal' ? { preventScroll: true } : undefined);
      }
      global.solMoves?.seatNotice?.();
      return;
    }

    bodyElement().classList.add(BODY_ACTIVE_CLASS);
    applyMarkers(dialog);
    // Before the page is inert: what has focus in a notice there takes it along.
    global.solMoves?.seatNotice?.();
    applyInert(dialog);
    restoreDialogTabIndex(dialog);

    if (previousDialog !== dialog) {
      const focused = document.activeElement;
      if (!focused || !dialog.contains(focused)) {
        focusReturning(dialog);
      }
    }
  }

  function scheduleReconcile() {
    if (reconcileQueued) return;
    reconcileQueued = true;
    global.requestAnimationFrame(() => {
      reconcileQueued = false;
      reconcile();
    });
  }

  function handleFocusIn(event) {
    const target = event.target;
    if (!target || !isInDocumentBody(target)) return;

    if (!activeDialog && !isInsideManagedDialog(target)) {
      lastOutsideFocus = target;
      return;
    }

    // Focus moving into a dialog that has just opened over the active one:
    // it is the new top, so reconcile now rather than pull focus back.
    if (activeDialog && !activeDialog.contains(target)) {
      const opening = openDialogHolding(target);
      if (opening && opening !== activeDialog) reconcile();
    }

    if (activeDialog && !activeDialog.contains(target)) {
      focusDialog(activeDialog, lastTabWasBackward);
      return;
    }

    if (activeDialog) lastInsideFocus.set(activeDialog, target);
  }

  function openDialogHolding(element) {
    for (let node = element; node && node !== document.body; node = node.parentElement) {
      if (isManagedDialog(node)) return isRenderedOpen(node) ? node : null;
    }
    return null;
  }

  function handleKeyDown(event) {
    if (event.key !== 'Tab') return;
    lastTabWasBackward = Boolean(event.shiftKey);
    if (!activeDialog) return;
    if (!shouldWrapFocus(activeDialog, document.activeElement, lastTabWasBackward)) return;
    event.preventDefault();
    event.stopPropagation();
    focusDialog(activeDialog, lastTabWasBackward);
  }

  function init() {
    if (initialized) return;
    initialized = true;

    observer = new MutationObserver(scheduleReconcile);
    observer.observe(bodyElement(), {
      attributes: true,
      attributeFilter: ['hidden', 'style', 'class', 'aria-modal', 'role'],
      childList: true,
      subtree: true,
    });
    document.addEventListener('focusin', handleFocusIn, true);
    document.addEventListener('keydown', handleKeyDown, true);
    // The rest of the shell can load after the first mount. Hear that mount
    // too; reconcile below still covers a page that has not mounted.
    if (typeof global.bindWorkspaceMount === 'function') global.bindWorkspaceMount(reconcile);
    else document.addEventListener('workspace:mounted', reconcile);
    reconcile();
  }

  // A back closes the error box and the report, and this is where they hear of it:
  // after the router, so a glance under a box can tell it isn't on top (router.js
  // loads before this file), and before any view, so a view that goes back to a row
  // of its own finds the page free to take focus.
  global.addEventListener('popstate', () => { global.dispatchEvent(new CustomEvent('sol-dashboard-back')); });

  global.ConveyModalLayer = { init, reconcile, isRendered: isRenderedOpen, isReconnecting: () => reconnecting };
  global.whenShellReady(init);
})(window);
