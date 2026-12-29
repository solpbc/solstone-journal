// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

export const locale = document.documentElement.lang;
// The digits in our Marathi and Burmese messages. WebView2 would write native ones.
export const formatLocale = locale === 'mr' || locale === 'my' ? `${locale}-u-nu-latn` : locale;
const catalog = globalThis.SolstoneI18nBundles['journal-windows-app'];

export function t(key, args = {}, tag = locale) {
  const rtl = /^(?:ar|he|fa|ur)\b/i.test(tag);
  return catalog.render(tag, 'journal.windows.' + key, Object.entries(args), { useIsolating: rtl });
}
