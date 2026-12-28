// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
// Generated; regenerate from the catalog. Fluent runtime: see LICENSE.fluent.
(() => {
"use strict";
const types = (() => {
/**
 * The `FluentType` class is the base of Fluent's type system.
 *
 * Fluent types wrap JavaScript values and store additional configuration for
 * them, which can then be used in the `toString` method together with a proper
 * `Intl` formatter.
 */
class FluentType {
    /**
     * Create a `FluentType` instance.
     *
     * @param value The JavaScript value to wrap.
     */
    constructor(value) {
        this.value = value;
    }
    /**
     * Unwrap the raw value stored by this `FluentType`.
     */
    valueOf() {
        return this.value;
    }
}
/**
 * A `FluentType` representing no correct value.
 */
class FluentNone extends FluentType {
    /**
     * Create an instance of `FluentNone` with an optional fallback value.
     * @param value The fallback value of this `FluentNone`.
     */
    constructor(value = "???") {
        super(value);
    }
    /**
     * Format this `FluentNone` to the fallback string.
     */
    toString(scope) {
        return `{${this.value}}`;
    }
}
/**
 * A `FluentType` representing a number.
 *
 * A `FluentNumber` instance stores the number value of the number it
 * represents. It may also store an option bag of options which will be passed
 * to `Intl.NumerFormat` when the `FluentNumber` is formatted to a string.
 */
class FluentNumber extends FluentType {
    /**
     * Create an instance of `FluentNumber` with options to the
     * `Intl.NumberFormat` constructor.
     *
     * @param value The number value of this `FluentNumber`.
     * @param opts Options which will be passed to `Intl.NumberFormat`.
     */
    constructor(value, opts = {}) {
        super(value);
        this.opts = opts;
    }
    /**
     * Format this `FluentNumber` to a string.
     */
    toString(scope) {
        try {
            const nf = scope.memoizeIntlObject(Intl.NumberFormat, this.opts);
            return nf.format(this.value);
        }
        catch (err) {
            scope.reportError(err);
            return this.value.toString(10);
        }
    }
}
/**
 * A `FluentType` representing a date and time.
 *
 * A `FluentDateTime` instance stores the number value of the date it
 * represents, as a numerical timestamp in milliseconds. It may also store an
 * option bag of options which will be passed to `Intl.DateTimeFormat` when the
 * `FluentDateTime` is formatted to a string.
 */
class FluentDateTime extends FluentType {
    /**
     * Create an instance of `FluentDateTime` with options to the
     * `Intl.DateTimeFormat` constructor.
     *
     * @param value The number value of this `FluentDateTime`, in milliseconds.
     * @param opts Options which will be passed to `Intl.DateTimeFormat`.
     */
    constructor(value, opts = {}) {
        super(value);
        this.opts = opts;
    }
    /**
     * Format this `FluentDateTime` to a string.
     */
    toString(scope) {
        try {
            const dtf = scope.memoizeIntlObject(Intl.DateTimeFormat, this.opts);
            return dtf.format(this.value);
        }
        catch (err) {
            scope.reportError(err);
            return new Date(this.value).toISOString();
        }
    }
}
return { FluentType, FluentNone, FluentNumber, FluentDateTime };
})();
const scope = (() => {
class Scope {
    constructor(bundle, errors, args) {
        /**
         * The Set of patterns already encountered during this resolution.
         * Used to detect and prevent cyclic resolutions.
         * @ignore
         */
        this.dirty = new WeakSet();
        /** A dict of parameters passed to a TermReference. */
        this.params = null;
        /**
         * The running count of placeables resolved so far.
         * Used to detect the Billion Laughs and Quadratic Blowup attacks.
         * @ignore
         */
        this.placeables = 0;
        this.bundle = bundle;
        this.errors = errors;
        this.args = args;
    }
    reportError(error) {
        if (!this.errors || !(error instanceof Error)) {
            throw error;
        }
        this.errors.push(error);
    }
    memoizeIntlObject(ctor, opts) {
        let cache = this.bundle._intls.get(ctor);
        if (!cache) {
            cache = {};
            this.bundle._intls.set(ctor, cache);
        }
        let id = JSON.stringify(opts);
        if (!cache[id]) {
            cache[id] = new ctor(this.bundle.locales, opts);
        }
        return cache[id];
    }
}
return { Scope };
})();
const memoizer = (() => {
const cache = new Map();
function getMemoizerForLocale(locales) {
    const stringLocale = Array.isArray(locales) ? locales.join(" ") : locales;
    let memoizer = cache.get(stringLocale);
    if (memoizer === undefined) {
        memoizer = new Map();
        cache.set(stringLocale, memoizer);
    }
    return memoizer;
}
return { getMemoizerForLocale };
})();
const resolver = (() => {
/* global Intl */
/**
 * @overview
 *
 * The role of the Fluent resolver is to format a `Pattern` to an instance of
 * `FluentValue`. For performance reasons, primitive strings are considered
 * such instances, too.
 *
 * Translations can contain references to other messages or variables,
 * conditional logic in form of select expressions, traits which describe their
 * grammatical features, and can use Fluent builtins which make use of the
 * `Intl` formatters to format numbers and dates into the bundle's languages.
 * See the documentation of the Fluent syntax for more information.
 *
 * In case of errors the resolver will try to salvage as much of the
 * translation as possible. In rare situations where the resolver didn't know
 * how to recover from an error it will return an instance of `FluentNone`.
 *
 * All expressions resolve to an instance of `FluentValue`. The caller should
 * use the `toString` method to convert the instance to a native value.
 *
 * Functions in this file pass around an instance of the `Scope` class, which
 * stores the data required for successful resolution and error recovery.
 */
const { FluentType, FluentNone, FluentNumber, FluentDateTime, } = types;
/**
 * The maximum number of placeables which can be expanded in a single call to
 * `formatPattern`. The limit protects against the Billion Laughs and Quadratic
 * Blowup attacks.
 */
const MAX_PLACEABLES = 100;
/** Unicode bidi isolation characters. */
const FSI = "\u2068";
const PDI = "\u2069";
/** Helper: match a variant key to the given selector. */
function match(scope, selector, key) {
    if (key === selector) {
        // Both are strings.
        return true;
    }
    // XXX Consider comparing options too, e.g. minimumFractionDigits.
    if (key instanceof FluentNumber &&
        selector instanceof FluentNumber &&
        key.value === selector.value) {
        return true;
    }
    if (selector instanceof FluentNumber && typeof key === "string") {
        let category = scope
            .memoizeIntlObject(Intl.PluralRules, selector.opts)
            .select(selector.value);
        if (key === category) {
            return true;
        }
    }
    return false;
}
/** Helper: resolve the default variant from a list of variants. */
function getDefault(scope, variants, star) {
    if (variants[star]) {
        return resolvePattern(scope, variants[star].value);
    }
    scope.reportError(new RangeError("No default"));
    return new FluentNone();
}
/** Helper: resolve arguments to a call expression. */
function getArguments(scope, args) {
    const positional = [];
    const named = Object.create(null);
    for (const arg of args) {
        if (arg.type === "narg") {
            named[arg.name] = resolveExpression(scope, arg.value);
        }
        else {
            positional.push(resolveExpression(scope, arg));
        }
    }
    return { positional, named };
}
/** Resolve an expression to a Fluent type. */
function resolveExpression(scope, expr) {
    switch (expr.type) {
        case "str":
            return expr.value;
        case "num":
            return new FluentNumber(expr.value, {
                minimumFractionDigits: expr.precision,
            });
        case "var":
            return resolveVariableReference(scope, expr);
        case "mesg":
            return resolveMessageReference(scope, expr);
        case "term":
            return resolveTermReference(scope, expr);
        case "func":
            return resolveFunctionReference(scope, expr);
        case "select":
            return resolveSelectExpression(scope, expr);
        default:
            return new FluentNone();
    }
}
/** Resolve a reference to a variable. */
function resolveVariableReference(scope, { name }) {
    let arg;
    if (scope.params) {
        // We're inside a TermReference. It's OK to reference undefined parameters.
        if (Object.prototype.hasOwnProperty.call(scope.params, name)) {
            arg = scope.params[name];
        }
        else {
            return new FluentNone(`$${name}`);
        }
    }
    else if (scope.args &&
        Object.prototype.hasOwnProperty.call(scope.args, name)) {
        // We're in the top-level Pattern or inside a MessageReference. Missing
        // variables references produce ReferenceErrors.
        arg = scope.args[name];
    }
    else {
        scope.reportError(new ReferenceError(`Unknown variable: $${name}`));
        return new FluentNone(`$${name}`);
    }
    // Return early if the argument already is an instance of FluentType.
    if (arg instanceof FluentType) {
        return arg;
    }
    // Convert the argument to a Fluent type.
    switch (typeof arg) {
        case "string":
            return arg;
        case "number":
            return new FluentNumber(arg);
        case "object":
            if (arg instanceof Date) {
                return new FluentDateTime(arg.getTime());
            }
        // eslint-disable-next-line no-fallthrough
        default:
            scope.reportError(new TypeError(`Variable type not supported: $${name}, ${typeof arg}`));
            return new FluentNone(`$${name}`);
    }
}
/** Resolve a reference to another message. */
function resolveMessageReference(scope, { name, attr }) {
    const message = scope.bundle._messages.get(name);
    if (!message) {
        scope.reportError(new ReferenceError(`Unknown message: ${name}`));
        return new FluentNone(name);
    }
    if (attr) {
        const attribute = message.attributes[attr];
        if (attribute) {
            return resolvePattern(scope, attribute);
        }
        scope.reportError(new ReferenceError(`Unknown attribute: ${attr}`));
        return new FluentNone(`${name}.${attr}`);
    }
    if (message.value) {
        return resolvePattern(scope, message.value);
    }
    scope.reportError(new ReferenceError(`No value: ${name}`));
    return new FluentNone(name);
}
/** Resolve a call to a Term with key-value arguments. */
function resolveTermReference(scope, { name, attr, args }) {
    const id = `-${name}`;
    const term = scope.bundle._terms.get(id);
    if (!term) {
        scope.reportError(new ReferenceError(`Unknown term: ${id}`));
        return new FluentNone(id);
    }
    if (attr) {
        const attribute = term.attributes[attr];
        if (attribute) {
            // Every TermReference has its own variables.
            scope.params = getArguments(scope, args).named;
            const resolved = resolvePattern(scope, attribute);
            scope.params = null;
            return resolved;
        }
        scope.reportError(new ReferenceError(`Unknown attribute: ${attr}`));
        return new FluentNone(`${id}.${attr}`);
    }
    scope.params = getArguments(scope, args).named;
    const resolved = resolvePattern(scope, term.value);
    scope.params = null;
    return resolved;
}
/** Resolve a call to a Function with positional and key-value arguments. */
function resolveFunctionReference(scope, { name, args }) {
    // Some functions are built-in. Others may be provided by the runtime via
    // the `FluentBundle` constructor.
    let func = scope.bundle._functions[name];
    if (!func) {
        scope.reportError(new ReferenceError(`Unknown function: ${name}()`));
        return new FluentNone(`${name}()`);
    }
    if (typeof func !== "function") {
        scope.reportError(new TypeError(`Function ${name}() is not callable`));
        return new FluentNone(`${name}()`);
    }
    try {
        let resolved = getArguments(scope, args);
        return func(resolved.positional, resolved.named);
    }
    catch (err) {
        scope.reportError(err);
        return new FluentNone(`${name}()`);
    }
}
/** Resolve a select expression to the member object. */
function resolveSelectExpression(scope, { selector, variants, star }) {
    let sel = resolveExpression(scope, selector);
    if (sel instanceof FluentNone) {
        return getDefault(scope, variants, star);
    }
    // Match the selector against keys of each variant, in order.
    for (const variant of variants) {
        const key = resolveExpression(scope, variant.key);
        if (match(scope, sel, key)) {
            return resolvePattern(scope, variant.value);
        }
    }
    return getDefault(scope, variants, star);
}
/** Resolve a pattern (a complex string with placeables). */
function resolveComplexPattern(scope, ptn) {
    if (scope.dirty.has(ptn)) {
        scope.reportError(new RangeError("Cyclic reference"));
        return new FluentNone();
    }
    // Tag the pattern as dirty for the purpose of the current resolution.
    scope.dirty.add(ptn);
    const result = [];
    // Wrap interpolations with Directional Isolate Formatting characters
    // only when the pattern has more than one element.
    const useIsolating = scope.bundle._useIsolating && ptn.length > 1;
    for (const elem of ptn) {
        if (typeof elem === "string") {
            result.push(scope.bundle._transform(elem));
            continue;
        }
        scope.placeables++;
        if (scope.placeables > MAX_PLACEABLES) {
            scope.dirty.delete(ptn);
            // This is a fatal error which causes the resolver to instantly bail out
            // on this pattern. The length check protects against excessive memory
            // usage, and throwing protects against eating up the CPU when long
            // placeables are deeply nested.
            throw new RangeError(`Too many placeables expanded: ${scope.placeables}, ` +
                `max allowed is ${MAX_PLACEABLES}`);
        }
        if (useIsolating) {
            result.push(FSI);
        }
        result.push(resolveExpression(scope, elem).toString(scope));
        if (useIsolating) {
            result.push(PDI);
        }
    }
    scope.dirty.delete(ptn);
    return result.join("");
}
/**
 * Resolve a simple or a complex Pattern to a FluentString
 * (which is really the string primitive).
 */
function resolvePattern(scope, value) {
    // Resolve a simple pattern.
    if (typeof value === "string") {
        return scope.bundle._transform(value);
    }
    return resolveComplexPattern(scope, value);
}
return { resolveComplexPattern };
})();
const builtins = (() => {
/**
 * @overview
 *
 * The FTL resolver ships with a number of functions built-in.
 *
 * Each function take two arguments:
 *   - args - an array of positional args
 *   - opts - an object of key-value args
 *
 * Arguments to functions are guaranteed to already be instances of
 * `FluentValue`.  Functions must return `FluentValues` as well.
 */
const { FluentNone, FluentNumber, FluentDateTime, } = types;
function values(opts, allowed) {
    const unwrapped = Object.create(null);
    for (const [name, opt] of Object.entries(opts)) {
        if (allowed.includes(name)) {
            unwrapped[name] = opt.valueOf();
        }
    }
    return unwrapped;
}
const NUMBER_ALLOWED = [
    "unitDisplay",
    "currencyDisplay",
    "useGrouping",
    "minimumIntegerDigits",
    "minimumFractionDigits",
    "maximumFractionDigits",
    "minimumSignificantDigits",
    "maximumSignificantDigits",
];
/**
 * The implementation of the `NUMBER()` builtin available to translations.
 *
 * Translations may call the `NUMBER()` builtin in order to specify formatting
 * options of a number. For example:
 *
 *     pi = The value of \u03c0 is {NUMBER($pi, maximumFractionDigits: 2)}.
 *
 * The implementation expects an array of `FluentValues` representing the
 * positional arguments, and an object of named `FluentValues` representing the
 * named parameters.
 *
 * The following options are recognized:
 *
 *     unitDisplay
 *     currencyDisplay
 *     useGrouping
 *     minimumIntegerDigits
 *     minimumFractionDigits
 *     maximumFractionDigits
 *     minimumSignificantDigits
 *     maximumSignificantDigits
 *
 * Other options are ignored.
 *
 * @param args The positional arguments passed to this `NUMBER()`.
 * @param opts The named argments passed to this `NUMBER()`.
 */
function NUMBER(args, opts) {
    let arg = args[0];
    if (arg instanceof FluentNone) {
        return new FluentNone(`NUMBER(${arg.valueOf()})`);
    }
    if (arg instanceof FluentNumber) {
        return new FluentNumber(arg.valueOf(), {
            ...arg.opts,
            ...values(opts, NUMBER_ALLOWED),
        });
    }
    if (arg instanceof FluentDateTime) {
        return new FluentNumber(arg.valueOf(), {
            ...values(opts, NUMBER_ALLOWED),
        });
    }
    throw new TypeError("Invalid argument to NUMBER");
}
const DATETIME_ALLOWED = [
    "dateStyle",
    "timeStyle",
    "fractionalSecondDigits",
    "dayPeriod",
    "hour12",
    "weekday",
    "era",
    "year",
    "month",
    "day",
    "hour",
    "minute",
    "second",
    "timeZoneName",
];
/**
 * The implementation of the `DATETIME()` builtin available to translations.
 *
 * Translations may call the `DATETIME()` builtin in order to specify
 * formatting options of a number. For example:
 *
 *     now = It's {DATETIME($today, month: "long")}.
 *
 * The implementation expects an array of `FluentValues` representing the
 * positional arguments, and an object of named `FluentValues` representing the
 * named parameters.
 *
 * The following options are recognized:
 *
 *     dateStyle
 *     timeStyle
 *     fractionalSecondDigits
 *     dayPeriod
 *     hour12
 *     weekday
 *     era
 *     year
 *     month
 *     day
 *     hour
 *     minute
 *     second
 *     timeZoneName
 *
 * Other options are ignored.
 *
 * @param args The positional arguments passed to this `DATETIME()`.
 * @param opts The named argments passed to this `DATETIME()`.
 */
function DATETIME(args, opts) {
    let arg = args[0];
    if (arg instanceof FluentNone) {
        return new FluentNone(`DATETIME(${arg.valueOf()})`);
    }
    if (arg instanceof FluentDateTime) {
        return new FluentDateTime(arg.valueOf(), {
            ...arg.opts,
            ...values(opts, DATETIME_ALLOWED),
        });
    }
    if (arg instanceof FluentNumber) {
        return new FluentDateTime(arg.valueOf(), {
            ...values(opts, DATETIME_ALLOWED),
        });
    }
    throw new TypeError("Invalid argument to DATETIME");
}
return { NUMBER, DATETIME };
})();
const bundle = (() => {
const { resolveComplexPattern } = resolver;
const { Scope } = scope;
const { FluentNone } = types;
const { NUMBER, DATETIME } = builtins;
const { getMemoizerForLocale } = memoizer;
/**
 * Message bundles are single-language stores of translation resources. They are
 * responsible for formatting message values and attributes to strings.
 */
class FluentBundle {
    /**
     * Create an instance of `FluentBundle`.
     *
     * @example
     * ```js
     * let bundle = new FluentBundle(["en-US", "en"]);
     *
     * let bundle = new FluentBundle(locales, {useIsolating: false});
     *
     * let bundle = new FluentBundle(locales, {
     *   useIsolating: true,
     *   functions: {
     *     NODE_ENV: () => process.env.NODE_ENV
     *   }
     * });
     * ```
     *
     * @param locales - Used to instantiate `Intl` formatters used by translations.
     * @param options - Optional configuration for the bundle.
     */
    constructor(locales, { functions, useIsolating = true, transform = (v) => v, } = {}) {
        /** @ignore */
        this._terms = new Map();
        /** @ignore */
        this._messages = new Map();
        this.locales = Array.isArray(locales) ? locales : [locales];
        this._functions = {
            NUMBER,
            DATETIME,
            ...functions,
        };
        this._useIsolating = useIsolating;
        this._transform = transform;
        this._intls = getMemoizerForLocale(locales);
    }
    /**
     * Check if a message is present in the bundle.
     *
     * @param id - The identifier of the message to check.
     */
    hasMessage(id) {
        return this._messages.has(id);
    }
    /**
     * Return a raw unformatted message object from the bundle.
     *
     * Raw messages are `{value, attributes}` shapes containing translation units
     * called `Patterns`. `Patterns` are implementation-specific; they should be
     * treated as black boxes and formatted with `FluentBundle.formatPattern`.
     *
     * @param id - The identifier of the message to check.
     */
    getMessage(id) {
        return this._messages.get(id);
    }
    /**
     * Add a translation resource to the bundle.
     *
     * @example
     * ```js
     * let res = new FluentResource("foo = Foo");
     * bundle.addResource(res);
     * bundle.getMessage("foo");
     * // \u2192 {value: .., attributes: {..}}
     * ```
     *
     * @param res
     * @param options
     */
    addResource(res, { allowOverrides = false, } = {}) {
        const errors = [];
        for (let i = 0; i < res.body.length; i++) {
            let entry = res.body[i];
            if (entry.id.startsWith("-")) {
                // Identifiers starting with a dash (-) define terms. Terms are private
                // and cannot be retrieved from FluentBundle.
                if (allowOverrides === false && this._terms.has(entry.id)) {
                    errors.push(new Error(`Attempt to override an existing term: "${entry.id}"`));
                    continue;
                }
                this._terms.set(entry.id, entry);
            }
            else {
                if (allowOverrides === false && this._messages.has(entry.id)) {
                    errors.push(new Error(`Attempt to override an existing message: "${entry.id}"`));
                    continue;
                }
                this._messages.set(entry.id, entry);
            }
        }
        return errors;
    }
    /**
     * Format a `Pattern` to a string.
     *
     * Format a raw `Pattern` into a string. `args` will be used to resolve
     * references to variables passed as arguments to the translation.
     *
     * In case of errors `formatPattern` will try to salvage as much of the
     * translation as possible and will still return a string. For performance
     * reasons, the encountered errors are not returned but instead are appended
     * to the `errors` array passed as the third argument.
     *
     * If `errors` is omitted, the first encountered error will be thrown.
     *
     * @example
     * ```js
     * let errors = [];
     * bundle.addResource(
     *     new FluentResource("hello = Hello, {$name}!"));
     *
     * let hello = bundle.getMessage("hello");
     * if (hello.value) {
     *     bundle.formatPattern(hello.value, {name: "Jane"}, errors);
     *     // Returns "Hello, Jane!" and `errors` is empty.
     *
     *     bundle.formatPattern(hello.value, undefined, errors);
     *     // Returns "Hello, {$name}!" and `errors` is now:
     *     // [<ReferenceError: Unknown variable: name>]
     * }
     * ```
     */
    formatPattern(pattern, args = null, errors = null) {
        // Resolve a simple pattern without creating a scope. No error handling is
        // required; by definition simple patterns don't have placeables.
        if (typeof pattern === "string") {
            return this._transform(pattern);
        }
        // Resolve a complex pattern.
        let scope = new Scope(this, errors, args);
        try {
            let value = resolveComplexPattern(scope, pattern);
            return value.toString(scope);
        }
        catch (err) {
            if (scope.errors && err instanceof Error) {
                scope.errors.push(err);
                return new FluentNone().toString(scope);
            }
            throw err;
        }
    }
}
return { FluentBundle };
})();
const resource = (() => {
// This regex is used to iterate through the beginnings of messages and terms.
// With the /m flag, the ^ matches at the beginning of every line.
const RE_MESSAGE_START = /^(-?[a-zA-Z][\w-]*) *= */gm;
// Both Attributes and Variants are parsed in while loops. These regexes are
// used to break out of them.
const RE_ATTRIBUTE_START = /\.([a-zA-Z][\w-]*) *= */y;
const RE_VARIANT_START = /\*?\[/y;
const RE_NUMBER_LITERAL = /(-?[0-9]+(?:\.([0-9]+))?)/y;
const RE_IDENTIFIER = /([a-zA-Z][\w-]*)/y;
const RE_REFERENCE = /([$-])?([a-zA-Z][\w-]*)(?:\.([a-zA-Z][\w-]*))?/y;
const RE_FUNCTION_NAME = /^[A-Z][A-Z0-9_-]*$/;
// A "run" is a sequence of text or string literal characters which don't
// require any special handling. For TextElements such special characters are: {
// (starts a placeable), and line breaks which require additional logic to check
// if the next line is indented. For StringLiterals they are: \ (starts an
// escape sequence), " (ends the literal), and line breaks which are not allowed
// in StringLiterals. Note that string runs may be empty; text runs may not.
const RE_TEXT_RUN = /([^{}\n\r]+)/y;
const RE_STRING_RUN = /([^\\"\n\r]*)/y;
// Escape sequences.
const RE_STRING_ESCAPE = /\\([\\"])/y;
const RE_UNICODE_ESCAPE = /\\u([a-fA-F0-9]{4})|\\U([a-fA-F0-9]{6})/y;
// Used for trimming TextElements and indents.
const RE_LEADING_NEWLINES = /^\n+/;
const RE_TRAILING_SPACES = / +$/;
// Used in makeIndent to strip spaces from blank lines and normalize CRLF to LF.
const RE_BLANK_LINES = / *\r?\n/g;
// Used in makeIndent to measure the indentation.
const RE_INDENT = /( *)$/;
// Common tokens.
const TOKEN_BRACE_OPEN = /{\s*/y;
const TOKEN_BRACE_CLOSE = /\s*}/y;
const TOKEN_BRACKET_OPEN = /\[\s*/y;
const TOKEN_BRACKET_CLOSE = /\s*] */y;
const TOKEN_PAREN_OPEN = /\s*\(\s*/y;
const TOKEN_ARROW = /\s*->\s*/y;
const TOKEN_COLON = /\s*:\s*/y;
// Note the optional comma. As a deviation from the Fluent EBNF, the parser
// doesn't enforce commas between call arguments.
const TOKEN_COMMA = /\s*,?\s*/y;
const TOKEN_BLANK = /\s+/y;
/**
 * Fluent Resource is a structure storing parsed localization entries.
 */
class FluentResource {
    constructor(source) {
        this.body = [];
        RE_MESSAGE_START.lastIndex = 0;
        let cursor = 0;
        // Iterate over the beginnings of messages and terms to efficiently skip
        // comments and recover from errors.
        while (true) {
            let next = RE_MESSAGE_START.exec(source);
            if (next === null) {
                break;
            }
            cursor = RE_MESSAGE_START.lastIndex;
            try {
                this.body.push(parseMessage(next[1]));
            }
            catch (err) {
                if (err instanceof SyntaxError) {
                    // Don't report any Fluent syntax errors. Skip directly to the
                    // beginning of the next message or term.
                    continue;
                }
                throw err;
            }
        }
        // The parser implementation is inlined below for performance reasons,
        // as well as for convenience of accessing `source` and `cursor`.
        // The parser focuses on minimizing the number of false negatives at the
        // expense of increasing the risk of false positives. In other words, it
        // aims at parsing valid Fluent messages with a success rate of 100%, but it
        // may also parse a few invalid messages which the reference parser would
        // reject. The parser doesn't perform any validation and may produce entries
        // which wouldn't make sense in the real world. For best results users are
        // advised to validate translations with the fluent-syntax parser
        // pre-runtime.
        // The parser makes an extensive use of sticky regexes which can be anchored
        // to any offset of the source string without slicing it. Errors are thrown
        // to bail out of parsing of ill-formed messages.
        function test(re) {
            re.lastIndex = cursor;
            return re.test(source);
        }
        // Advance the cursor by the char if it matches. May be used as a predicate
        // (was the match found?) or, if errorClass is passed, as an assertion.
        function consumeChar(char, errorClass) {
            if (source[cursor] === char) {
                cursor++;
                return true;
            }
            if (errorClass) {
                throw new errorClass(`Expected ${char}`);
            }
            return false;
        }
        // Advance the cursor by the token if it matches. May be used as a predicate
        // (was the match found?) or, if errorClass is passed, as an assertion.
        function consumeToken(re, errorClass) {
            if (test(re)) {
                cursor = re.lastIndex;
                return true;
            }
            if (errorClass) {
                throw new errorClass(`Expected ${re.toString()}`);
            }
            return false;
        }
        // Execute a regex, advance the cursor, and return all capture groups.
        function match(re) {
            re.lastIndex = cursor;
            let result = re.exec(source);
            if (result === null) {
                throw new SyntaxError(`Expected ${re.toString()}`);
            }
            cursor = re.lastIndex;
            return result;
        }
        // Execute a regex, advance the cursor, and return the capture group.
        function match1(re) {
            return match(re)[1];
        }
        function parseMessage(id) {
            let value = parsePattern();
            let attributes = parseAttributes();
            if (value === null && Object.keys(attributes).length === 0) {
                throw new SyntaxError("Expected message value or attributes");
            }
            return { id, value, attributes };
        }
        function parseAttributes() {
            let attrs = Object.create(null);
            while (test(RE_ATTRIBUTE_START)) {
                let name = match1(RE_ATTRIBUTE_START);
                let value = parsePattern();
                if (value === null) {
                    throw new SyntaxError("Expected attribute value");
                }
                attrs[name] = value;
            }
            return attrs;
        }
        function parsePattern() {
            let first;
            // First try to parse any simple text on the same line as the id.
            if (test(RE_TEXT_RUN)) {
                first = match1(RE_TEXT_RUN);
            }
            // If there's a placeable on the first line, parse a complex pattern.
            if (source[cursor] === "{" || source[cursor] === "}") {
                // Re-use the text parsed above, if possible.
                return parsePatternElements(first ? [first] : [], Infinity);
            }
            // RE_TEXT_VALUE stops at newlines. Only continue parsing the pattern if
            // what comes after the newline is indented.
            let indent = parseIndent();
            if (indent) {
                if (first) {
                    // If there's text on the first line, the blank block is part of the
                    // translation content in its entirety.
                    return parsePatternElements([first, indent], indent.length);
                }
                // Otherwise, we're dealing with a block pattern, i.e. a pattern which
                // starts on a new line. Discrad the leading newlines but keep the
                // inline indent; it will be used by the dedentation logic.
                indent.value = trim(indent.value, RE_LEADING_NEWLINES);
                return parsePatternElements([indent], indent.length);
            }
            if (first) {
                // It was just a simple inline text after all.
                return trim(first, RE_TRAILING_SPACES);
            }
            return null;
        }
        // Parse a complex pattern as an array of elements.
        function parsePatternElements(elements = [], commonIndent) {
            while (true) {
                if (test(RE_TEXT_RUN)) {
                    elements.push(match1(RE_TEXT_RUN));
                    continue;
                }
                if (source[cursor] === "{") {
                    elements.push(parsePlaceable());
                    continue;
                }
                if (source[cursor] === "}") {
                    throw new SyntaxError("Unbalanced closing brace");
                }
                let indent = parseIndent();
                if (indent) {
                    elements.push(indent);
                    commonIndent = Math.min(commonIndent, indent.length);
                    continue;
                }
                break;
            }
            let lastIndex = elements.length - 1;
            let lastElement = elements[lastIndex];
            // Trim the trailing spaces in the last element if it's a TextElement.
            if (typeof lastElement === "string") {
                elements[lastIndex] = trim(lastElement, RE_TRAILING_SPACES);
            }
            let baked = [];
            for (let element of elements) {
                if (element instanceof Indent) {
                    // Dedent indented lines by the maximum common indent.
                    element = element.value.slice(0, element.value.length - commonIndent);
                }
                if (element) {
                    baked.push(element);
                }
            }
            return baked;
        }
        function parsePlaceable() {
            consumeToken(TOKEN_BRACE_OPEN, SyntaxError);
            let selector = parseInlineExpression();
            if (consumeToken(TOKEN_BRACE_CLOSE)) {
                return selector;
            }
            if (consumeToken(TOKEN_ARROW)) {
                let variants = parseVariants();
                consumeToken(TOKEN_BRACE_CLOSE, SyntaxError);
                return {
                    type: "select",
                    selector,
                    ...variants,
                };
            }
            throw new SyntaxError("Unclosed placeable");
        }
        function parseInlineExpression() {
            if (source[cursor] === "{") {
                // It's a nested placeable.
                return parsePlaceable();
            }
            if (test(RE_REFERENCE)) {
                let [, sigil, name, attr = null] = match(RE_REFERENCE);
                if (sigil === "$") {
                    return { type: "var", name };
                }
                if (consumeToken(TOKEN_PAREN_OPEN)) {
                    let args = parseArguments();
                    if (sigil === "-") {
                        // A parameterized term: -term(...).
                        return { type: "term", name, attr, args };
                    }
                    if (RE_FUNCTION_NAME.test(name)) {
                        return { type: "func", name, args };
                    }
                    throw new SyntaxError("Function names must be all upper-case");
                }
                if (sigil === "-") {
                    // A non-parameterized term: -term.
                    return {
                        type: "term",
                        name,
                        attr,
                        args: [],
                    };
                }
                return { type: "mesg", name, attr };
            }
            return parseLiteral();
        }
        function parseArguments() {
            let args = [];
            while (true) {
                switch (source[cursor]) {
                    case ")": // End of the argument list.
                        cursor++;
                        return args;
                    case undefined: // EOF
                        throw new SyntaxError("Unclosed argument list");
                }
                args.push(parseArgument());
                // Commas between arguments are treated as whitespace.
                consumeToken(TOKEN_COMMA);
            }
        }
        function parseArgument() {
            let expr = parseInlineExpression();
            if (expr.type !== "mesg") {
                return expr;
            }
            if (consumeToken(TOKEN_COLON)) {
                // The reference is the beginning of a named argument.
                return {
                    type: "narg",
                    name: expr.name,
                    value: parseLiteral(),
                };
            }
            // It's a regular message reference.
            return expr;
        }
        function parseVariants() {
            let variants = [];
            let count = 0;
            let star;
            while (test(RE_VARIANT_START)) {
                if (consumeChar("*")) {
                    star = count;
                }
                let key = parseVariantKey();
                let value = parsePattern();
                if (value === null) {
                    throw new SyntaxError("Expected variant value");
                }
                variants[count++] = { key, value };
            }
            if (count === 0) {
                return null;
            }
            if (star === undefined) {
                throw new SyntaxError("Expected default variant");
            }
            return { variants, star };
        }
        function parseVariantKey() {
            consumeToken(TOKEN_BRACKET_OPEN, SyntaxError);
            let key;
            if (test(RE_NUMBER_LITERAL)) {
                key = parseNumberLiteral();
            }
            else {
                key = {
                    type: "str",
                    value: match1(RE_IDENTIFIER),
                };
            }
            consumeToken(TOKEN_BRACKET_CLOSE, SyntaxError);
            return key;
        }
        function parseLiteral() {
            if (test(RE_NUMBER_LITERAL)) {
                return parseNumberLiteral();
            }
            if (source[cursor] === '"') {
                return parseStringLiteral();
            }
            throw new SyntaxError("Invalid expression");
        }
        function parseNumberLiteral() {
            let [, value, fraction = ""] = match(RE_NUMBER_LITERAL);
            let precision = fraction.length;
            return {
                type: "num",
                value: parseFloat(value),
                precision,
            };
        }
        function parseStringLiteral() {
            consumeChar('"', SyntaxError);
            let value = "";
            while (true) {
                value += match1(RE_STRING_RUN);
                if (source[cursor] === "\\") {
                    value += parseEscapeSequence();
                    continue;
                }
                if (consumeChar('"')) {
                    return { type: "str", value };
                }
                // We've reached an EOL of EOF.
                throw new SyntaxError("Unclosed string literal");
            }
        }
        // Unescape known escape sequences.
        function parseEscapeSequence() {
            if (test(RE_STRING_ESCAPE)) {
                return match1(RE_STRING_ESCAPE);
            }
            if (test(RE_UNICODE_ESCAPE)) {
                let [, codepoint4, codepoint6] = match(RE_UNICODE_ESCAPE);
                let codepoint = parseInt(codepoint4 || codepoint6, 16);
                return codepoint <= 0xd7ff || 0xe000 <= codepoint
                    ? // It's a Unicode scalar value.
                        String.fromCodePoint(codepoint)
                    : // Lonely surrogates can cause trouble when the parsing result is
                        // saved using UTF-8. Use U+FFFD REPLACEMENT CHARACTER instead.
                        "\ufffd";
            }
            throw new SyntaxError("Unknown escape sequence");
        }
        // Parse blank space. Return it if it looks like indent before a pattern
        // line. Skip it othwerwise.
        function parseIndent() {
            let start = cursor;
            consumeToken(TOKEN_BLANK);
            // Check the first non-blank character after the indent.
            switch (source[cursor]) {
                case ".":
                case "[":
                case "*":
                case "}":
                case undefined: // EOF
                    // A special character. End the Pattern.
                    return false;
                case "{":
                    // Placeables don't require indentation (in EBNF: block-placeable).
                    // Continue the Pattern.
                    return makeIndent(source.slice(start, cursor));
            }
            // If the first character on the line is not one of the special characters
            // listed above, it's a regular text character. Check if there's at least
            // one space of indent before it.
            if (source[cursor - 1] === " ") {
                // It's an indented text character (in EBNF: indented-char). Continue
                // the Pattern.
                return makeIndent(source.slice(start, cursor));
            }
            // A not-indented text character is likely the identifier of the next
            // message. End the Pattern.
            return false;
        }
        // Trim blanks in text according to the given regex.
        function trim(text, re) {
            return text.replace(re, "");
        }
        // Normalize a blank block and extract the indent details.
        function makeIndent(blank) {
            let value = blank.replace(RE_BLANK_LINES, "\n");
            // eslint-disable-next-line @typescript-eslint/no-non-null-assertion
            let length = RE_INDENT.exec(blank)[1].length;
            return new Indent(value, length);
        }
    }
}
class Indent {
    constructor(value, length) {
        this.value = value;
        this.length = length;
    }
}
return { FluentResource };
})();
const { FluentBundle } = bundle;
const { FluentResource } = resource;
const CATALOGS = {
"en-US": "k0 = pair a device\n\nk1 = open a terminal\n\nk2 = nothing moved. your journal was always here.\n\nk3 = backup keeps your journal safe. set it up from your journal.\n\nk4 = backup\n\nk5 = solstone\n\nk6 = your browser didn't open.\n\nk7 = this window moves on when you finish.\n\nk8 = finish setting up in your browser\n\nk9 = cancel\n\nk10 = choose\n\nk11 = close\n\nk12 = this is your journal\n\nk13 = continue\n\nk14 = continue in the solstone app\n\nk15 = copied \u2713\n\nk16 = copied\n\nk17 = copy\n\nk18 = couldn't copy. select the text and copy it.\n\nk19 = copy pairing link\n\nk20 = expires in { $time }\n\nk21 = pair a device and it joins your journal.\n\nk22 = no devices yet\n\nk23 = couldn't load your devices\n\nk24 = loading devices\u2026\n\nk25 = start the journal, then try again.\n\nk26 = your journal isn't running\n\nk27 = another journal\n\nk28 = devices\n\nk29 = disk used\n\nk30 = not running\n\nk31 = not running\n\nk32 = running\n\nk33 = starting\u2026\n\nk34 = stopped\n\nk35 = stopping\u2026\n\nk36 = download the solstone app for windows\n\nk37 = { $done } of { $total }\n\nk38 = task_installed must be a boolean\n\nk39 = journal didn't say why\n\nk40 = couldn't run { \"solstone journal\" }: { $error }\n\nk41 = couldn't run the journal command. try again.\n\nk42 = that download isn't the one on screen\n\nk43 = unknown flow intent { $intent }\n\nk44 = that folder isn't there\n\nk45 = couldn't open the folder picker. try again.\n\nk46 = choose where your journal lives\n\nk47 = setup has already started in the solstone app. open it to finish.\n\nk48 = couldn't skip app setup. quit and reopen the journal app to check setup.\n\nk49 = could not continue in the solstone app. try again.\n\nk50 = an icon image isn't bytes\n\nk51 = too many icon images\n\nk52 = no icon images\n\nk53 = no icon image\n\nk54 = no icon size\n\nk55 = the { $side } px icon image is not a { $side } px PNG\n\nk56 = unexpected icon size { $side }\n\nk57 = that isn't your journal's address\n\nk58 = the journal isn't answering\n\nk59 = your journal answered { $status }\n\nk60 = your journal didn't answer as expected. try again.\n\nk61 = that mark isn't the one on screen\n\nk62 = another action is already running. wait for it to finish, then try again.\n\nk63 = that page isn't one the app opens\n\nk64 = that isn't a pairing link\n\nk65 = missing on parameter\n\nk66 = couldn't save your journal list. check your app settings file and try again.\n\nk67 = unexpected redirect destination\n\nk68 = unknown request { $command }\n\nk69 = { $method } { $path } isn't a journal route the app uses\n\nk70 = this PC is missing the Microsoft Edge WebView2 Runtime. install the WebView2 Runtime from Microsoft, then open journal again.\n\nk71 = native setup actions are unavailable in this build\n\nk72 = finish setting up in the solstone app before changing journals.\n\nk73 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk74 = invalid setup copy JSON: { $error }\n\nk75 = setup sequence is unavailable in this build\n\nk76 = couldn't start setup: { $error }\n\nk77 = couldn't start setup. try again.\n\nk78 = the journal's setup state could not be read\n\nk79 = setup didn't finish\n\nk80 = setup didn't finish: { $error }\n\nk81 = windows couldn't open { $target }\n\nk82 = couldn't open that folder.\n\nk83 = couldn't open the sign-in list (windows error { $opened })\n\nk84 = couldn't open the sign-in list. try again.\n\nk85 = couldn't change the sign-in list (windows error { $result })\n\nk86 = couldn't change the sign-in list. try again.\n\nk87 = the journal reported no status\n\nk88 = unexpected status schema { $schema }\n\nk89 = could not save this step. try again.\n\nk90 = couldn't open a terminal: { $error }\n\nk91 = couldn't open a terminal. try again.\n\nk92 = unknown thinking choice\n\nk93 = local thinking is unavailable on this device\n\nk94 = the journal app couldn't open its window.{ \"\\u000a\" }{ $reason }\n\nk95 = the journal app couldn't open its window. restart the journal app and try again.\n\nk96 = status\n\nk97 = running\n\nk98 = this app keeps your journal running on this PC. your journal itself opens in your browser.\n\nk99 = your journal, at a glance\n\nk100 = journal found\n\nk101 = last seen { $relative }\n\nk102 = last seen just now\n\nk103 = last seen just now \u00b7 paired { $date }\n\nk104 = last seen { $relative } \u00b7 paired { $date }\n\nk105 = last seen unknown\n\nk106 = last seen unknown \u00b7 paired { $date }\n\nk107 = open a fresh pairing link to pair a device.\n\nk108 = pairing link expired\n\nk109 = location\n\nk110 = to change journals, finish setup in the solstone app or skip that step. you can pair the app later in devices.\n\nk111 = skip app setup\n\nk112 = setup stops.\n\nk113 = if you restore this journal's backup there, the new journal takes it over, and this one stops backing up until you turn it on again.\n\nk114 = other journals on this PC\n\nk115 = both have the same mark, so your devices reach whichever one is running.\n\nk116 = the one in { $path } shares this encrypted backup operated by sol pbc, and only one can use it. if this journal stops backing up, turn it on again in backup.\n\nk117 = start a new journal\n\nk118 = your journal in { $path } stops and stays there, unchanged. setup starts next, where you can restore from a backup.\n\nk119 = start a new journal?\n\nk120 = your journal stops and stays in its folder, unchanged. during setup you can restore from a backup, and you can come back to this one here.\n\nk121 = switch\n\nk122 = your journal in { $path } stops and stays there, unchanged. you can come back to it here.\n\nk123 = switch to the journal in { $path }?\n\nk124 = switch to this journal\n\nk125 = let's create your journal on this PC\n\nk126 = clear dashboard PIN\n\nk127 = your memories stay in your journal. the dashboard will open without a PIN on every device.\n\nk128 = clear PIN\n\nk129 = couldn't clear the dashboard PIN. try again.\n\nk130 = dashboard PIN is off.\n\nk131 = clear dashboard PIN?\n\nk132 = your journal, not set up yet\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = your\u00b7journal\n\nk135 = your journal's mark, unavailable right now\n\nk136 = mark\u00b7unavailable\n\nk137 = downloading\u2026\n\nk138 = repair or reinstall the journal app, then restart your journal.\n\nk139 = close your journal to devices on your network? any device connected over your network now will disconnect.\n\nk140 = close to devices on your network\n\nk141 = closed to devices on your network\n\nk142 = the solstone app on this PC can still pair from here, and so can another device once your private network is on. to pair a phone or another computer over your own network, open your journal to it.\n\nk143 = the solstone app on this PC can still pair from here, and so can another device once your private network is on. to pair a phone or another computer over your own network, open your journal to it. windows may then ask whether journal can use the network, and on a standard account an administrator has to allow it.\n\nk144 = couldn't change whether your journal is open to devices on your network. try again.\n\nk145 = couldn't check whether your journal is open to devices on your network.\n\nk146 = devices can't reach your journal right now.\n\nk147 = open to devices on your network\n\nk148 = your journal stays open to devices on your network while \"agents on your network\" is on.\n\nk149 = your journal stays open to devices on your network while \"agents on your network\" is on. if windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking journal. an administrator can allow it in Windows Security, under Firewall & network protection \u203a Allow an app through firewall.\n\nk150 = open to devices on your network\n\nk151 = devices on the same network can pair with your journal directly.\n\nk152 = devices on the same network can pair with your journal directly. if windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking journal. an administrator can allow it in Windows Security, under Firewall & network protection \u203a Allow an app through firewall.\n\nk153 = your journal stays open to devices on your network while \"agents on your network\" is on. it closes to them when you turn that off in agents, in your journal.\n\nk154 = your journal stays open to devices on your network while \"agents on your network\" is on. it closes to them when you turn that off in agents, in your journal. if windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking journal. an administrator can allow it in Windows Security, under Firewall & network protection \u203a Allow an app through firewall.\n\nk155 = never connected\n\nk156 = never connected \u00b7 paired { $date }\n\nk157 = open backup\n\nk158 = open the setup page\n\nk159 = open a fresh pairing link\n\nk160 = open your journal\n\nk161 = try opening the page again\n\nk162 = one journal runs on a computer at a time, and another account here is running its own. yours can start once that account stops its journal or logs off.\n\nk163 = another account's journal is running on this computer\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = pair the solstone app on this PC\n\nk166 = done\n\nk167 = \"{ $label }\" can now reach your journal\n\nk168 = a new device can now reach your journal\n\nk169 = on that device, check it shows this same mark, then answer there. didn't pair it?\n\nk170 = on that device, check it shows this same mark, then answer there. it can reach your journal from anywhere. didn't pair it?\n\nk171 = if the solstone app asks, check it shows this same mark, then answer there. didn't pair it?\n\nk172 = couldn't unpair this device. try again, or remove it under devices.\n\nk173 = unpaired. the device can't reach your journal until it's paired again.\n\nk174 = unpair this device\n\nk175 = your journal is closed to devices on your network, so another device can't reach it directly yet. open your journal to devices on your network, or turn on your private network to pair from anywhere. the solstone app on this PC can still pair.\n\nk176 = pairing code\n\nk177 = couldn't open pairing\n\nk178 = scan this code or open the pairing link on the device you want to add.\n\nk179 = opening pairing\u2026\n\nk180 = this pairing link works only for the solstone app on this PC. it's copied, so paste it into the solstone app to pair.\n\nk181 = this pairing link works only for the solstone app on this PC. copy it, then paste it into the solstone app to pair.\n\nk182 = backup\n\nk183 = devices\n\nk184 = home\n\nk185 = location\n\nk186 = run state\n\nk187 = startup\n\nk188 = updates\n\nk189 = peer journals\n\nk190 = quit journal\n\nk191 = stopping your journal\u2026\n\nk192 = turn on your private network in your journal \u2192\n\nk193 = remove\n\nk194 = { $name } loses access to your journal. you can pair it again later.\n\nk195 = couldn't remove this device\n\nk196 = remove { $name }?\n\nk197 = restart\n\nk198 = run state \u2192\n\nk199 = the solstone app\n\nk200 = runs on this PC. your microphone, screen and computer sound each stay off until you turn them on.\n\nk201 = your journal\n\nk202 = what this sets up\n\nk203 = journal folder\n\nk204 = this folder overlaps another journal on this PC. choose a different folder.\n\nk205 = everything your journal keeps stays in this folder, on this PC.\n\nk206 = where your journal lives\n\nk207 = go back to the journal in { $path }\n\nk208 = your journal\n\nk209 = lives on this PC and keeps everything that goes into it.\n\nk210 = model requests stay on this PC. continue starts the download.\n\nk211 = enter your name as plain text.\n\nk212 = enter a name, not a file path.\n\nk213 = enter a name you go by, not a generic label. your journal uses it to tell you apart from others.\n\nk214 = enter the name you want your journal to use.\n\nk215 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk216 = your name\n\nk217 = first name, or what you go by\n\nk218 = on this PC\n\nk219 = restore from a backup\n\nk220 = start automatically after you sign in to this PC.\n\nk221 = start setup\n\nk222 = step { $n } of 8\n\nk223 = setup stopped before it finished.\n\nk224 = this can take a minute.\n\nk225 = your journal stays on this PC whatever you choose. this only decides where thinking happens.\n\nk226 = thinking\n\nk227 = helps your journal make sense of what it keeps. you choose where during setup, or later.\n\nk228 = where does the thinking happen?\n\nk229 = setting up your journal\n\nk230 = show in File Explorer\n\nk231 = sign-in launch failed\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = start\n\nk238 = start the journal when you sign in\n\nk239 = startup\n\nk240 = couldn't read journal status\n\nk241 = setting up the model\n\nk242 = checking this PC\n\nk243 = downloading models\n\nk244 = preparing your journal\n\nk245 = starting your journal\n\nk246 = stop\n\nk247 = journal\n\nk248 = try again\n\nk249 = unknown\n\nk250 = unnamed device\n\nk251 = couldn't complete that update action. try again.\n\nk252 = check for updates automatically\n\nk253 = download updates in the background\n\nk254 = automatic updates\n\nk255 = the journal app will download it in the background when this connection allows it.\n\nk256 = version { $target } is available\n\nk257 = check again\n\nk258 = check now\n\nk259 = checking\u2026\n\nk260 = version { $downloaded } is downloaded. checking for a newer one\u2026\n\nk261 = every day\n\nk262 = this connection is metered, so the download is waiting.\n\nk263 = this connection does not allow a background download, so it is waiting.\n\nk264 = this connection is roaming, so the download is waiting.\n\nk265 = the connection is not known to allow a background download, so it is waiting.\n\nk266 = download\n\nk267 = version { $downloaded } stays downloaded until the new one finishes.\n\nk268 = downloading { $target }\n\nk269 = the journal could not finish the check.\n\nk270 = the journal could not finish the check. the downloaded update is still here.\n\nk271 = the check failed\n\nk272 = the download did not finish.\n\nk273 = the download did not finish. version { $downloaded } is still downloaded.\n\nk274 = the download failed\n\nk275 = the downloaded update is still here. the journal installs it the next time the journal app starts.\n\nk276 = the downloaded update is no longer available. check for an update again.\n\nk277 = the update did not finish\n\nk278 = the update could not start. the downloaded update is still here.\n\nk279 = the update did not start\n\nk280 = journal { $version }\n\nk281 = how often\n\nk282 = install now\n\nk283 = the journal app is applying the update.\n\nk284 = installing { $downloaded }\n\nk285 = just now\n\nk286 = last checked { $relative }\n\nk287 = every month\n\nk288 = never checked for updates\n\nk289 = couldn't save your update settings. check your app settings file and try again.\n\nk290 = no usage data is sent. a check fetches the version list. a background download runs only on an unrestricted connection.\n\nk291 = version { $downloaded } is downloaded. the journal installs it the next time the journal app starts.\n\nk292 = retry check\n\nk293 = retry download\n\nk294 = this build cannot check for updates on its own.\n\nk295 = updates are unavailable\n\nk296 = the journal is up to date\n\nk297 = every week\n\nk298 = what happened\n\nk299 = your devices\n\n",
"es-419": "k0 = vincular un dispositivo\n\nk1 = abrir una terminal\n\nk2 = nada se movi\u00f3. tu diario siempre estuvo aqu\u00ed.\n\nk3 = la copia de seguridad mantiene tu diario a salvo. config\u00farala desde tu diario.\n\nk4 = copia de seguridad\n\nk5 = solstone\n\nk6 = tu navegador no se abri\u00f3.\n\nk7 = al terminar, esta ventana pasa al siguiente paso.\n\nk8 = termina de configurar en tu navegador\n\nk9 = cancelar\n\nk10 = elegir\n\nk11 = cerrar\n\nk12 = este es tu diario\n\nk13 = continuar\n\nk14 = continuar en la app de solstone\n\nk15 = copiado \u2713\n\nk16 = copiado\n\nk17 = copiar\n\nk18 = no se pudo copiar. selecciona el texto y c\u00f3pialo.\n\nk19 = copiar enlace de vinculaci\u00f3n\n\nk20 = vence en { $time }\n\nk21 = vincula un dispositivo y se une a tu diario.\n\nk22 = todav\u00eda no hay dispositivos\n\nk23 = no se pudieron cargar tus dispositivos\n\nk24 = cargando dispositivos\u2026\n\nk25 = inicia el diario y vuelve a intentarlo.\n\nk26 = tu diario no est\u00e1 en ejecuci\u00f3n\n\nk27 = otro diario\n\nk28 = dispositivos\n\nk29 = espacio en disco utilizado\n\nk30 = no est\u00e1 en ejecuci\u00f3n\n\nk31 = no est\u00e1 en ejecuci\u00f3n\n\nk32 = en ejecuci\u00f3n\n\nk33 = iniciando\u2026\n\nk34 = detenido\n\nk35 = deteniendo\u2026\n\nk36 = descargar la app de solstone para windows\n\nk37 = { $done } de { $total }\n\nk38 = task_installed debe ser un booleano\n\nk39 = el diario no dijo por qu\u00e9\n\nk40 = no se pudo ejecutar { \"solstone journal\" }: { $error }\n\nk41 = no se pudo ejecutar el comando del diario. vuelve a intentarlo.\n\nk42 = esa descarga no es la que est\u00e1 en pantalla\n\nk43 = intenci\u00f3n de flujo desconocida { $intent }\n\nk44 = esa carpeta no est\u00e1\n\nk45 = no se pudo abrir el selector de carpetas. vuelve a intentarlo.\n\nk46 = elige d\u00f3nde vive tu diario\n\nk47 = la configuraci\u00f3n inicial ya comenz\u00f3 en la app de solstone. \u00e1brela para terminar.\n\nk48 = no se pudo omitir la configuraci\u00f3n inicial de la app. sal de la app del diario y vu\u00e9lvela a abrir para revisar la configuraci\u00f3n inicial.\n\nk49 = no se pudo continuar en la app de solstone. vuelve a intentarlo.\n\nk50 = la imagen del icono no est\u00e1 en bytes\n\nk51 = demasiadas im\u00e1genes de icono\n\nk52 = no hay im\u00e1genes de icono\n\nk53 = no hay imagen de icono\n\nk54 = no hay tama\u00f1o de icono\n\nk55 = la imagen de icono de { $side } px no es un PNG de { $side } px\n\nk56 = tama\u00f1o de icono inesperado { $side }\n\nk57 = esa no es la direcci\u00f3n de tu diario\n\nk58 = el diario no responde\n\nk59 = tu diario respondi\u00f3 { $status }\n\nk60 = tu diario no respondi\u00f3 como se esperaba. vuelve a intentarlo.\n\nk61 = esa marca no es la que est\u00e1 en pantalla\n\nk62 = ya hay otra acci\u00f3n en curso. espera a que termine y vuelve a intentarlo.\n\nk63 = la app no abre esa p\u00e1gina\n\nk64 = ese no es un enlace de vinculaci\u00f3n\n\nk65 = falta el par\u00e1metro on\n\nk66 = no se pudo guardar la lista de tus diarios. revisa el archivo de configuraci\u00f3n de la app y vuelve a intentarlo.\n\nk67 = destino de redirecci\u00f3n inesperado\n\nk68 = solicitud desconocida { $command }\n\nk69 = { $method } { $path } no es una ruta del diario que la app use\n\nk70 = a esta PC le falta Microsoft Edge WebView2 Runtime. instala WebView2 Runtime desde Microsoft y luego abre journal de nuevo.\n\nk71 = las acciones nativas de configuraci\u00f3n inicial no est\u00e1n disponibles en esta compilaci\u00f3n\n\nk72 = termina la configuraci\u00f3n inicial en la app de solstone antes de cambiar de diario.\n\nk73 = no se pudo revisar el estado de configuraci\u00f3n inicial de la app, as\u00ed que no puedes cambiar de diario ahora. cierra y vuelve a abrir la app del diario para revisar de nuevo. si sigue bloqueado, contacta a soporte.\n\nk74 = JSON de textos de configuraci\u00f3n no v\u00e1lido: { $error }\n\nk75 = la secuencia de configuraci\u00f3n inicial no est\u00e1 disponible en esta compilaci\u00f3n\n\nk76 = no se pudo iniciar la configuraci\u00f3n inicial: { $error }\n\nk77 = no se pudo iniciar la configuraci\u00f3n inicial. vuelve a intentarlo.\n\nk78 = no se pudo leer el estado de configuraci\u00f3n inicial del diario\n\nk79 = la configuraci\u00f3n inicial no termin\u00f3\n\nk80 = la configuraci\u00f3n inicial no termin\u00f3: { $error }\n\nk81 = windows no pudo abrir { $target }\n\nk82 = no se pudo abrir esa carpeta.\n\nk83 = no se pudo abrir la lista de apps de inicio (error de windows { $opened })\n\nk84 = no se pudo abrir la lista de apps de inicio. vuelve a intentarlo.\n\nk85 = no se pudo cambiar la lista de apps de inicio (error de windows { $result })\n\nk86 = no se pudo cambiar la lista de apps de inicio. vuelve a intentarlo.\n\nk87 = el diario no report\u00f3 ning\u00fan estado\n\nk88 = esquema de estado inesperado { $schema }\n\nk89 = no se pudo guardar este paso. vuelve a intentarlo.\n\nk90 = no se pudo abrir una terminal: { $error }\n\nk91 = no se pudo abrir una terminal. vuelve a intentarlo.\n\nk92 = elecci\u00f3n de razonamiento desconocida\n\nk93 = el razonamiento local no est\u00e1 disponible en este dispositivo\n\nk94 = la app del diario no pudo abrir su ventana.{ \"\\u000a\" }{ $reason }\n\nk95 = la app del diario no pudo abrir su ventana. reinicia la app del diario y vuelve a intentarlo.\n\nk96 = estado\n\nk97 = en ejecuci\u00f3n\n\nk98 = esta app mantiene tu diario en ejecuci\u00f3n en esta PC. tu diario en s\u00ed se abre en tu navegador.\n\nk99 = tu diario, de un vistazo\n\nk100 = diario encontrado\n\nk101 = \u00faltima conexi\u00f3n: { $relative }\n\nk102 = \u00faltima conexi\u00f3n: justo ahora\n\nk103 = \u00faltima conexi\u00f3n: justo ahora \u00b7 vinculaci\u00f3n: { $date }\n\nk104 = \u00faltima conexi\u00f3n: { $relative } \u00b7 vinculaci\u00f3n: { $date }\n\nk105 = \u00faltima conexi\u00f3n desconocida\n\nk106 = \u00faltima conexi\u00f3n desconocida \u00b7 vinculaci\u00f3n: { $date }\n\nk107 = abre un enlace de vinculaci\u00f3n nuevo para vincular un dispositivo.\n\nk108 = enlace de vinculaci\u00f3n vencido\n\nk109 = ubicaci\u00f3n\n\nk110 = para cambiar de diario, termina la configuraci\u00f3n inicial en la app de solstone u omite ese paso. puedes vincular la app m\u00e1s tarde en dispositivos.\n\nk111 = omitir configuraci\u00f3n inicial de la app\n\nk112 = la configuraci\u00f3n inicial se detiene.\n\nk113 = si restauras ah\u00ed la copia de seguridad de este diario, el diario nuevo se hace cargo de ella, y este diario deja de hacer la copia de seguridad hasta que la vuelvas a activar.\n\nk114 = otros diarios en esta PC\n\nk115 = ambos tienen la misma marca, as\u00ed que tus dispositivos se conectan con el que est\u00e9 en ejecuci\u00f3n.\n\nk116 = el que est\u00e1 en { $path } comparte esta copia de seguridad cifrada operada por sol pbc, y solo uno puede usarla. si este diario deja de hacer la copia de seguridad, vuelve a activarla en copia de seguridad.\n\nk117 = iniciar un diario nuevo\n\nk118 = tu diario en { $path } se detiene y se queda ah\u00ed, sin cambios. despu\u00e9s empieza la configuraci\u00f3n inicial, donde puedes restaurar desde una copia de seguridad.\n\nk119 = \u00bfiniciar un diario nuevo?\n\nk120 = tu diario se detiene y se queda en su carpeta, sin cambios. durante la configuraci\u00f3n inicial puedes restaurar desde una copia de seguridad, y puedes volver a este desde aqu\u00ed.\n\nk121 = cambiar\n\nk122 = tu diario en { $path } se detiene y se queda ah\u00ed, sin cambios. puedes volver a \u00e9l desde aqu\u00ed.\n\nk123 = \u00bfcambiar al diario en { $path }?\n\nk124 = cambiar a este diario\n\nk125 = vamos a crear tu diario en esta PC\n\nk126 = borrar PIN del panel\n\nk127 = tus recuerdos se quedan en tu diario. el panel se abrir\u00e1 sin PIN en todos los dispositivos.\n\nk128 = borrar PIN\n\nk129 = no se pudo borrar el PIN del panel. vuelve a intentarlo.\n\nk130 = el PIN del panel est\u00e1 desactivado.\n\nk131 = \u00bfborrar el PIN del panel?\n\nk132 = tu diario, todav\u00eda sin configurar\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = tu\u00b7diario\n\nk135 = la marca de tu diario, no disponible ahora\n\nk136 = marca\u00b7no disponible\n\nk137 = descargando\u2026\n\nk138 = repara o reinstala la app del diario y luego reinicia tu diario.\n\nk139 = \u00bfcerrar tu diario a los dispositivos en tu red? cualquier dispositivo conectado por tu red ahora se desconectar\u00e1.\n\nk140 = cerrar a los dispositivos en tu red\n\nk141 = cerrado a los dispositivos en tu red\n\nk142 = la app de solstone en esta PC todav\u00eda puede vincularse desde aqu\u00ed, y otro dispositivo tambi\u00e9n cuando tu red privada est\u00e9 activada. para vincular un tel\u00e9fono u otra computadora por tu propia red, abre tu diario a esa red.\n\nk143 = la app de solstone en esta PC todav\u00eda puede vincularse desde aqu\u00ed, y otro dispositivo tambi\u00e9n cuando tu red privada est\u00e9 activada. para vincular un tel\u00e9fono u otra computadora por tu propia red, abre tu diario a esa red. windows puede entonces preguntar si journal puede usar la red, y en una cuenta est\u00e1ndar un administrador tiene que permitirlo.\n\nk144 = no se pudo cambiar el acceso a tu diario desde los dispositivos de tu red. vuelve a intentarlo.\n\nk145 = no se pudo revisar si tu diario est\u00e1 abierto para dispositivos de tu red.\n\nk146 = los dispositivos no pueden conectarse con tu diario en este momento.\n\nk147 = abierto a los dispositivos de tu red\n\nk148 = tu diario se queda abierto a los dispositivos en tu red mientras \"agentes en tu red\" est\u00e1 activado.\n\nk149 = tu diario se queda abierto a los dispositivos en tu red mientras \"agentes en tu red\" est\u00e1 activado. si windows no pregunt\u00f3 y un dispositivo todav\u00eda no puede conectarse con tu diario, una opci\u00f3n que elegiste antes en windows puede estar bloqueando journal. un administrador puede permitir el acceso en Seguridad de Windows \u203a Firewall y protecci\u00f3n de red \u203a Permitir a una aplicaci\u00f3n atravesar el firewall.\n\nk150 = abrir a los dispositivos de tu red\n\nk151 = los dispositivos en la misma red pueden vincularse directamente con tu diario.\n\nk152 = los dispositivos en la misma red pueden vincularse directamente con tu diario. si windows no pregunt\u00f3 y un dispositivo todav\u00eda no puede conectarse con tu diario, una opci\u00f3n que elegiste antes en windows puede estar bloqueando journal. un administrador puede permitir el acceso en Seguridad de Windows \u203a Firewall y protecci\u00f3n de red \u203a Permitir a una aplicaci\u00f3n atravesar el firewall.\n\nk153 = tu diario sigue abierto a los dispositivos de tu red mientras \"agentes en tu red\" est\u00e9 activado. se cierra para esos dispositivos cuando desactivas la opci\u00f3n en agentes, en tu diario.\n\nk154 = tu diario sigue abierto a los dispositivos de tu red mientras \"agentes en tu red\" est\u00e9 activado. se cierra para esos dispositivos cuando desactivas la opci\u00f3n en agentes, en tu diario. si windows no pregunt\u00f3 y un dispositivo todav\u00eda no puede conectarse con tu diario, una opci\u00f3n que elegiste antes en windows puede estar bloqueando journal. un administrador puede permitir el acceso en Seguridad de Windows \u203a Firewall y protecci\u00f3n de red \u203a Permitir a una aplicaci\u00f3n atravesar el firewall.\n\nk155 = nunca se conect\u00f3\n\nk156 = nunca se conect\u00f3 \u00b7 vinculado el { $date }\n\nk157 = abrir copia de seguridad\n\nk158 = abrir la p\u00e1gina de configuraci\u00f3n inicial\n\nk159 = abrir un enlace de vinculaci\u00f3n nuevo\n\nk160 = abrir tu diario\n\nk161 = try opening the page again\n\nk162 = solo puede funcionar un diario a la vez en una computadora. aqu\u00ed, otra cuenta ya est\u00e1 ejecutando el suyo. el tuyo podr\u00e1 iniciarse cuando la persona que usa esa cuenta detenga su diario o cierre sesi\u00f3n.\n\nk163 = el diario de otra cuenta se est\u00e1 ejecutando en esta computadora\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = vincular la app de solstone en esta PC\n\nk166 = listo\n\nk167 = \"{ $label }\" ya puede conectarse con tu diario\n\nk168 = un dispositivo nuevo ya puede conectarse con tu diario\n\nk169 = en ese dispositivo, revisa que muestre esta misma marca y responde ah\u00ed. \u00bfno lo vinculaste?\n\nk170 = en ese dispositivo, revisa que muestre esta misma marca y responde ah\u00ed. puede conectarse con tu diario desde cualquier lugar. \u00bfno lo vinculaste?\n\nk171 = si la app de solstone pregunta, revisa que muestre esta misma marca y responde ah\u00ed. \u00bfno lo vinculaste?\n\nk172 = no se pudo desvincular este dispositivo. vuelve a intentarlo, o qu\u00edtalo en dispositivos.\n\nk173 = desvinculado. el dispositivo no puede conectarse con tu diario hasta que se vuelva a vincular.\n\nk174 = desvincular este dispositivo\n\nk175 = tu diario est\u00e1 cerrado a los dispositivos en tu red, as\u00ed que otro dispositivo todav\u00eda no puede conectar con \u00e9l directamente. abre tu diario a los dispositivos en tu red, o activa tu red privada para vincular desde cualquier lugar. la app de solstone en esta PC todav\u00eda puede vincularse.\n\nk176 = c\u00f3digo de vinculaci\u00f3n\n\nk177 = no se pudo abrir la vinculaci\u00f3n\n\nk178 = escanea este c\u00f3digo o abre el enlace de vinculaci\u00f3n en el dispositivo que quieres agregar.\n\nk179 = abriendo la vinculaci\u00f3n\u2026\n\nk180 = este enlace de vinculaci\u00f3n solo funciona para la app de solstone en esta PC. est\u00e1 copiado, as\u00ed que p\u00e9galo en la app de solstone para vincular.\n\nk181 = este enlace de vinculaci\u00f3n solo funciona para la app de solstone en esta PC. c\u00f3pialo y luego p\u00e9galo en la app de solstone para vincular.\n\nk182 = copia de seguridad\n\nk183 = dispositivos\n\nk184 = inicio\n\nk185 = ubicaci\u00f3n\n\nk186 = estado de ejecuci\u00f3n\n\nk187 = arranque\n\nk188 = actualizaciones\n\nk189 = diarios conectados\n\nk190 = salir de journal\n\nk191 = deteniendo tu diario\u2026\n\nk192 = activa tu red privada en tu diario \u2192\n\nk193 = quitar\n\nk194 = { $name } pierde el acceso a tu diario. puedes volver a vincularlo m\u00e1s tarde.\n\nk195 = no se pudo quitar este dispositivo\n\nk196 = \u00bfquitar { $name }?\n\nk197 = reiniciar\n\nk198 = estado de ejecuci\u00f3n \u2192\n\nk199 = la app de solstone\n\nk200 = se ejecuta en esta PC. tu micr\u00f3fono, tu pantalla y el sonido de la computadora permanecen desactivados hasta que los actives.\n\nk201 = tu diario\n\nk202 = qu\u00e9 configura esto\n\nk203 = carpeta del diario\n\nk204 = esta carpeta se superpone con otro diario en esta PC. elige una carpeta distinta.\n\nk205 = todo lo que tu diario guarda se queda en esta carpeta, en esta PC.\n\nk206 = d\u00f3nde vive tu diario\n\nk207 = volver al diario en { $path }\n\nk208 = tu diario\n\nk209 = vive en esta PC y guarda todo lo que entra en \u00e9l.\n\nk210 = las solicitudes al modelo se quedan en esta PC. \"continuar\" inicia la descarga.\n\nk211 = escribe tu nombre como texto sin formato.\n\nk212 = escribe un nombre, no una ruta de archivo.\n\nk213 = escribe un nombre con el que te conozcan, no una etiqueta gen\u00e9rica. tu diario lo usa para distinguirte de otras personas.\n\nk214 = escribe el nombre que quieres que use tu diario.\n\nk215 = tu diario lo usa en res\u00famenes y transcripciones, y para saber qu\u00e9 voz es la tuya. puedes cambiarlo en cualquier momento en configuraci\u00f3n.\n\nk216 = tu nombre\n\nk217 = nombre de pila o c\u00f3mo te llaman\n\nk218 = en esta PC\n\nk219 = restaurar desde una copia de seguridad\n\nk220 = iniciar autom\u00e1ticamente despu\u00e9s de que inicies sesi\u00f3n en esta PC.\n\nk221 = iniciar la configuraci\u00f3n inicial\n\nk222 = paso { $n } de 8\n\nk223 = la configuraci\u00f3n inicial se detuvo antes de terminar.\n\nk224 = esto puede tardar un minuto.\n\nk225 = elijas lo que elijas, tu diario se queda en esta PC. esta elecci\u00f3n solo determina d\u00f3nde ocurre el razonamiento.\n\nk226 = razonamiento\n\nk227 = ayuda a tu diario a darle sentido a lo que guarda. eliges d\u00f3nde durante la configuraci\u00f3n inicial, o m\u00e1s tarde.\n\nk228 = \u00bfd\u00f3nde ocurre el razonamiento?\n\nk229 = configurando tu diario\n\nk230 = mostrar en el Explorador de archivos\n\nk231 = fall\u00f3 el arranque al iniciar sesi\u00f3n\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n    [many] { NUMBER($quantity, useGrouping: 0) } de bytes\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = iniciar\n\nk238 = iniciar el diario cuando inicies sesi\u00f3n\n\nk239 = arranque\n\nk240 = no se pudo leer el estado del diario\n\nk241 = configurando el modelo\n\nk242 = revisando esta PC\n\nk243 = descargando modelos\n\nk244 = preparando tu diario\n\nk245 = iniciando tu diario\n\nk246 = detener\n\nk247 = journal\n\nk248 = reintentar\n\nk249 = desconocido\n\nk250 = dispositivo sin nombre\n\nk251 = no se pudo completar esa acci\u00f3n de actualizaci\u00f3n. vuelve a intentarlo.\n\nk252 = buscar actualizaciones autom\u00e1ticamente\n\nk253 = descargar actualizaciones en segundo plano\n\nk254 = actualizaciones autom\u00e1ticas\n\nk255 = la app del diario la va a descargar en segundo plano cuando esta conexi\u00f3n la permita.\n\nk256 = la versi\u00f3n { $target } est\u00e1 disponible\n\nk257 = buscar de nuevo\n\nk258 = buscar ahora\n\nk259 = buscando\u2026\n\nk260 = la versi\u00f3n { $downloaded } est\u00e1 descargada. buscando una m\u00e1s nueva\u2026\n\nk261 = cada d\u00eda\n\nk262 = esta conexi\u00f3n es de uso medido, as\u00ed que la descarga est\u00e1 en espera.\n\nk263 = esta conexi\u00f3n no permite una descarga en segundo plano, as\u00ed que la descarga est\u00e1 en espera.\n\nk264 = esta conexi\u00f3n est\u00e1 en itinerancia, as\u00ed que la descarga est\u00e1 en espera.\n\nk265 = no se sabe si la conexi\u00f3n permite descargas en segundo plano. por eso la descarga est\u00e1 en espera.\n\nk266 = descargar\n\nk267 = la versi\u00f3n { $downloaded } se queda descargada hasta que la nueva termine.\n\nk268 = descargando { $target }\n\nk269 = el diario no pudo terminar la b\u00fasqueda.\n\nk270 = el diario no pudo terminar la b\u00fasqueda. la actualizaci\u00f3n descargada sigue aqu\u00ed.\n\nk271 = fall\u00f3 la b\u00fasqueda\n\nk272 = la descarga no termin\u00f3.\n\nk273 = la descarga no termin\u00f3. la versi\u00f3n { $downloaded } sigue descargada.\n\nk274 = fall\u00f3 la descarga\n\nk275 = la actualizaci\u00f3n descargada sigue aqu\u00ed. el diario la instala la pr\u00f3xima vez que se inicie la app del diario.\n\nk276 = la actualizaci\u00f3n descargada ya no est\u00e1 disponible. vuelve a buscar una actualizaci\u00f3n.\n\nk277 = la actualizaci\u00f3n no termin\u00f3\n\nk278 = la actualizaci\u00f3n no pudo iniciar. la actualizaci\u00f3n descargada sigue aqu\u00ed.\n\nk279 = la actualizaci\u00f3n no inici\u00f3\n\nk280 = journal { $version }\n\nk281 = con qu\u00e9 frecuencia\n\nk282 = instalar ahora\n\nk283 = la app del diario est\u00e1 aplicando la actualizaci\u00f3n.\n\nk284 = instalando { $downloaded }\n\nk285 = justo ahora\n\nk286 = \u00faltima b\u00fasqueda { $relative }\n\nk287 = cada mes\n\nk288 = nunca se buscaron actualizaciones\n\nk289 = no se pudo guardar tu configuraci\u00f3n de actualizaciones. revisa el archivo de configuraci\u00f3n de la app y vuelve a intentarlo.\n\nk290 = no se env\u00edan datos de uso. en cada b\u00fasqueda se obtiene la lista de versiones. una descarga en segundo plano solo ocurre en una conexi\u00f3n sin restricciones.\n\nk291 = la versi\u00f3n { $downloaded } est\u00e1 descargada. el diario la instala la pr\u00f3xima vez que se inicie la app del diario.\n\nk292 = reintentar la b\u00fasqueda\n\nk293 = reintentar la descarga\n\nk294 = esta compilaci\u00f3n no puede buscar actualizaciones por su cuenta.\n\nk295 = las actualizaciones no est\u00e1n disponibles\n\nk296 = el diario est\u00e1 actualizado\n\nk297 = cada semana\n\nk298 = qu\u00e9 pas\u00f3\n\nk299 = tus dispositivos\n\n",
"de": "k0 = Ger\u00e4t koppeln\n\nk1 = Terminal \u00f6ffnen\n\nk2 = nichts wurde verschoben. dein Journal war immer hier.\n\nk3 = eine Sicherung sch\u00fctzt dein Journal. richte sie direkt in deinem Journal ein.\n\nk4 = Sicherung\n\nk5 = solstone\n\nk6 = dein Browser hat sich nicht ge\u00f6ffnet.\n\nk7 = sobald du fertig bist, zeigt dieses Fenster den n\u00e4chsten Schritt.\n\nk8 = Ersteinrichtung in deinem Browser abschlie\u00dfen\n\nk9 = abbrechen\n\nk10 = w\u00e4hlen\n\nk11 = schlie\u00dfen\n\nk12 = das ist dein Journal\n\nk13 = fortfahren\n\nk14 = in der solstone-App fortfahren\n\nk15 = kopiert \u2713\n\nk16 = kopiert\n\nk17 = kopieren\n\nk18 = das Kopieren ist nicht gelungen. w\u00e4hle den Text aus und kopiere ihn.\n\nk19 = Kopplungslink kopieren\n\nk20 = l\u00e4uft in { $time } ab\n\nk21 = kopple ein Ger\u00e4t, und es tritt deinem Journal bei.\n\nk22 = noch keine Ger\u00e4te\n\nk23 = deine Ger\u00e4te lie\u00dfen sich nicht laden\n\nk24 = Ger\u00e4te werden geladen\u2026\n\nk25 = starte das Journal, dann versuch es noch einmal.\n\nk26 = dein Journal l\u00e4uft nicht\n\nk27 = ein anderes Journal\n\nk28 = Ger\u00e4te\n\nk29 = belegter Speicherplatz\n\nk30 = l\u00e4uft nicht\n\nk31 = l\u00e4uft nicht\n\nk32 = l\u00e4uft\n\nk33 = wird gestartet\u2026\n\nk34 = gestoppt\n\nk35 = wird gestoppt\u2026\n\nk36 = solstone-App f\u00fcr Windows herunterladen\n\nk37 = { $done } von { $total }\n\nk38 = task_installed muss ein boolescher Wert sein\n\nk39 = das Journal hat nicht gesagt, warum\n\nk40 = { \"solstone journal\" } lie\u00df sich nicht ausf\u00fchren: { $error }\n\nk41 = der Befehl journal konnte nicht ausgef\u00fchrt werden. versuch es noch einmal.\n\nk42 = dieser Download ist nicht der auf dem Bildschirm\n\nk43 = unbekannter Ablauf-Intent { $intent }\n\nk44 = dieser Ordner ist nicht da\n\nk45 = die Ordnerauswahl konnte nicht ge\u00f6ffnet werden. versuch es noch einmal.\n\nk46 = w\u00e4hle, wo dein Journal liegt\n\nk47 = die Ersteinrichtung hat in der solstone-App bereits begonnen. \u00f6ffne die App, um die Ersteinrichtung abzuschlie\u00dfen.\n\nk48 = die App-Ersteinrichtung konnte nicht \u00fcbersprungen werden. beende die Journal-App und \u00f6ffne sie erneut, um die Ersteinrichtung zu pr\u00fcfen.\n\nk49 = in der solstone-App lie\u00df sich nicht fortfahren. versuch es noch einmal.\n\nk50 = ein Symbolbild liegt nicht als Bytes vor\n\nk51 = zu viele Symbolbilder\n\nk52 = keine Symbolbilder\n\nk53 = kein Symbolbild\n\nk54 = keine Symbolgr\u00f6\u00dfe\n\nk55 = das Symbolbild mit { $side } px ist kein PNG mit { $side } px\n\nk56 = unerwartete Symbolgr\u00f6\u00dfe { $side }\n\nk57 = das ist nicht die Adresse deines Journals\n\nk58 = das Journal antwortet nicht\n\nk59 = dein Journal hat mit { $status } geantwortet\n\nk60 = dein Journal hat nicht wie erwartet geantwortet. versuch es noch einmal.\n\nk61 = diese mark ist nicht die auf dem Bildschirm\n\nk62 = eine andere Aktion l\u00e4uft bereits. warte, bis sie fertig ist, und versuch es dann noch einmal.\n\nk63 = die App \u00f6ffnet diese Seite nicht\n\nk64 = das ist kein Kopplungslink\n\nk65 = Parameter on fehlt\n\nk66 = die Liste deiner Journale konnte nicht gespeichert werden. pr\u00fcfe die Einstellungsdatei der App und versuch es noch einmal.\n\nk67 = unerwartetes Weiterleitungsziel\n\nk68 = unbekannte Anfrage { $command }\n\nk69 = { $method } { $path } ist keine Journal-Route, die die App nutzt\n\nk70 = auf diesem PC fehlt die Microsoft Edge WebView2 Runtime. installiere die WebView2 Runtime von Microsoft und \u00f6ffne journal danach erneut.\n\nk71 = systemeigene Ersteinrichtungsaktionen sind in diesem Build nicht verf\u00fcgbar\n\nk72 = schlie\u00dfe die Ersteinrichtung in der solstone-App ab, bevor du das Journal wechselst.\n\nk73 = der Einrichtungsstatus der App konnte nicht gepr\u00fcft werden, daher kannst du das Journal gerade nicht wechseln. schlie\u00dfe die Journal-App und \u00f6ffne sie erneut, um den Status noch einmal zu pr\u00fcfen. wenn das gesperrt bleibt, wende dich an den Support.\n\nk74 = ung\u00fcltiges JSON des Ersteinrichtungstexts: { $error }\n\nk75 = die Sequenz der Ersteinrichtung ist in diesem Build nicht verf\u00fcgbar\n\nk76 = Ersteinrichtung konnte nicht gestartet werden: { $error }\n\nk77 = die Ersteinrichtung konnte nicht gestartet werden. versuch es noch einmal.\n\nk78 = der Ersteinrichtungszustand des Journals lie\u00df sich nicht lesen\n\nk79 = Ersteinrichtung nicht abgeschlossen\n\nk80 = Ersteinrichtung nicht abgeschlossen: { $error }\n\nk81 = Windows konnte { $target } nicht \u00f6ffnen\n\nk82 = dieser Ordner konnte nicht ge\u00f6ffnet werden.\n\nk83 = die Liste der Autostart-Apps lie\u00df sich nicht \u00f6ffnen (Windows-Fehler { $opened })\n\nk84 = die Liste der Autostart-Apps konnte nicht ge\u00f6ffnet werden. versuch es noch einmal.\n\nk85 = die Liste der Autostart-Apps lie\u00df sich nicht \u00e4ndern (Windows-Fehler { $result })\n\nk86 = die Liste der Autostart-Apps konnte nicht ge\u00e4ndert werden. versuch es noch einmal.\n\nk87 = das Journal hat keinen Status gemeldet\n\nk88 = unerwartetes Statusschema { $schema }\n\nk89 = dieser Schritt lie\u00df sich nicht speichern. versuch es noch einmal.\n\nk90 = ein Terminal lie\u00df sich nicht \u00f6ffnen: { $error }\n\nk91 = ein Terminal konnte nicht ge\u00f6ffnet werden. versuch es noch einmal.\n\nk92 = unbekannte Wahl f\u00fcrs Denken\n\nk93 = lokales Denken ist auf diesem Ger\u00e4t nicht verf\u00fcgbar\n\nk94 = die Journal-App konnte ihr Fenster nicht \u00f6ffnen.{ \"\\u000a\" }{ $reason }\n\nk95 = die Journal-App konnte ihr Fenster nicht \u00f6ffnen. starte die Journal-App neu und versuch es noch einmal.\n\nk96 = Status\n\nk97 = l\u00e4uft\n\nk98 = diese App h\u00e4lt dein Journal auf diesem PC am Laufen. dein Journal selbst \u00f6ffnet sich in deinem Browser.\n\nk99 = dein Journal, auf einen Blick\n\nk100 = Journal gefunden\n\nk101 = zuletzt verbunden: { $relative }\n\nk102 = zuletzt verbunden: gerade eben\n\nk103 = zuletzt verbunden: gerade eben \u00b7 gekoppelt: { $date }\n\nk104 = zuletzt verbunden: { $relative } \u00b7 gekoppelt: { $date }\n\nk105 = letzte Verbindung unbekannt\n\nk106 = letzte Verbindung unbekannt \u00b7 gekoppelt: { $date }\n\nk107 = \u00f6ffne einen neuen Kopplungslink, um ein Ger\u00e4t zu koppeln.\n\nk108 = Kopplungslink abgelaufen\n\nk109 = Speicherort\n\nk110 = um das Journal zu wechseln, schlie\u00dfe die Ersteinrichtung in der solstone-App ab oder \u00fcberspringe diesen Schritt. du kannst die App sp\u00e4ter unter Ger\u00e4te koppeln.\n\nk111 = App-Ersteinrichtung \u00fcberspringen\n\nk112 = die Ersteinrichtung stoppt.\n\nk113 = wenn du die Sicherung dieses Journals dort wiederherstellst, \u00fcbernimmt das neue Journal sie, und das bisherige Journal sichert nicht mehr, bis du sie wieder einschaltest.\n\nk114 = andere Journale auf diesem PC\n\nk115 = beide haben dieselbe mark. deine Ger\u00e4te erreichen also das Journal, das gerade l\u00e4uft.\n\nk116 = das Journal in { $path } teilt sich diese von sol pbc betriebene verschl\u00fcsselte Sicherung, und nur eines kann sie nutzen. wenn dieses Journal nicht mehr sichert, schalte sie unter Sicherung wieder ein.\n\nk117 = neues Journal starten\n\nk118 = dein Journal in { $path } stoppt und bleibt dort, unver\u00e4ndert. als N\u00e4chstes beginnt die Ersteinrichtung, in der du aus einer Sicherung wiederherstellen kannst.\n\nk119 = ein neues Journal starten?\n\nk120 = dein Journal stoppt und bleibt in seinem Ordner, unver\u00e4ndert. w\u00e4hrend der Ersteinrichtung kannst du aus einer Sicherung wiederherstellen, und du kannst hier zu diesem zur\u00fcckkehren.\n\nk121 = wechseln\n\nk122 = dein Journal in { $path } stoppt und bleibt dort, unver\u00e4ndert. du kannst hier zu ihm zur\u00fcckkehren.\n\nk123 = zum Journal in { $path } wechseln?\n\nk124 = zu diesem Journal wechseln\n\nk125 = lass uns dein Journal auf diesem PC erstellen\n\nk126 = Dashboard-PIN l\u00f6schen\n\nk127 = deine Erinnerungen bleiben in deinem Journal. das Dashboard \u00f6ffnet sich auf jedem Ger\u00e4t ohne PIN.\n\nk128 = PIN l\u00f6schen\n\nk129 = die Dashboard-PIN konnte nicht gel\u00f6scht werden. versuch es noch einmal.\n\nk130 = Dashboard-PIN ist aus.\n\nk131 = Dashboard-PIN l\u00f6schen?\n\nk132 = dein Journal, noch nicht eingerichtet\n\nk133 = { $first }, { $second }\u202f\u00b7\u202f{ $words }\n\nk134 = dein\u00b7Journal\n\nk135 = die mark deines Journals, gerade nicht verf\u00fcgbar\n\nk136 = mark\u00b7nicht verf\u00fcgbar\n\nk137 = wird heruntergeladen\u2026\n\nk138 = repariere die Journal-App oder installiere sie neu, dann starte dein Journal neu.\n\nk139 = dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk schlie\u00dfen? jedes Ger\u00e4t, das gerade \u00fcber dein Netzwerk verbunden ist, wird getrennt.\n\nk140 = f\u00fcr Ger\u00e4te in deinem Netzwerk schlie\u00dfen\n\nk141 = f\u00fcr Ger\u00e4te in deinem Netzwerk geschlossen\n\nk142 = die solstone-App auf diesem PC kann von hier aus weiterhin koppeln, und ein anderes Ger\u00e4t auch, sobald dein privates Netzwerk an ist. um ein Telefon oder einen anderen Computer \u00fcber dein eigenes Netzwerk zu koppeln, \u00f6ffne dein Journal daf\u00fcr.\n\nk143 = die solstone-App auf diesem PC kann sich weiterhin von hier aus koppeln. sobald dein privates Netzwerk aktiv ist, kann das auch ein anderes Ger\u00e4t. \u00f6ffne dein Journal f\u00fcr dein eigenes Netzwerk, wenn du dar\u00fcber ein Telefon oder einen anderen Computer koppeln willst. Windows fragt dann m\u00f6glicherweise, ob journal das Netzwerk nutzen darf. bei einem Standardkonto muss das ein Administrator erlauben.\n\nk144 = es lie\u00df sich nicht \u00e4ndern, ob dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk offen ist. versuch es noch einmal.\n\nk145 = es konnte nicht gepr\u00fcft werden, ob dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk offen ist.\n\nk146 = Ger\u00e4te k\u00f6nnen dein Journal gerade nicht erreichen.\n\nk147 = f\u00fcr Ger\u00e4te in deinem Netzwerk offen\n\nk148 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" an ist.\n\nk149 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" an ist. wenn Windows nicht gefragt hat und ein Ger\u00e4t dein Journal noch immer nicht erreichen kann, blockiert m\u00f6glicherweise eine fr\u00fchere Einstellung in Windows die App journal. ein Administrator kann den Zugriff unter Windows-Sicherheit \u203a Firewall & Netzwerkschutz \u203a Zugriff von App durch Firewall zulassen erlauben.\n\nk150 = f\u00fcr Ger\u00e4te in deinem Netzwerk \u00f6ffnen\n\nk151 = Ger\u00e4te im selben Netzwerk k\u00f6nnen sich direkt mit deinem Journal koppeln.\n\nk152 = Ger\u00e4te im selben Netzwerk k\u00f6nnen sich direkt mit deinem Journal koppeln. wenn Windows nicht gefragt hat und ein Ger\u00e4t dein Journal noch immer nicht erreichen kann, blockiert m\u00f6glicherweise eine fr\u00fchere Einstellung in Windows die App journal. ein Administrator kann den Zugriff unter Windows-Sicherheit \u203a Firewall & Netzwerkschutz \u203a Zugriff von App durch Firewall zulassen erlauben.\n\nk153 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" aktiv ist. wenn du die Option im Bereich Agenten deines Journals ausschaltest, schlie\u00dft sich der Zugang f\u00fcr diese Ger\u00e4te.\n\nk154 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" aktiv ist. wenn du die Option im Bereich Agenten deines Journals ausschaltest, schlie\u00dft sich der Zugang f\u00fcr diese Ger\u00e4te. wenn Windows nicht gefragt hat und ein Ger\u00e4t dein Journal noch immer nicht erreichen kann, blockiert m\u00f6glicherweise eine fr\u00fchere Einstellung in Windows die App journal. ein Administrator kann den Zugriff unter Windows-Sicherheit \u203a Firewall & Netzwerkschutz \u203a Zugriff von App durch Firewall zulassen erlauben.\n\nk155 = nie verbunden\n\nk156 = nie verbunden \u00b7 gekoppelt { $date }\n\nk157 = Sicherung \u00f6ffnen\n\nk158 = Ersteinrichtungsseite \u00f6ffnen\n\nk159 = neuen Kopplungslink \u00f6ffnen\n\nk160 = dein Journal \u00f6ffnen\n\nk161 = try opening the page again\n\nk162 = auf einem Computer l\u00e4uft jeweils nur ein Journal, und ein anderes Konto hier l\u00e4sst sein eigenes laufen. deins kann starten, sobald dieses Konto sein Journal stoppt oder sich abmeldet.\n\nk163 = das Journal eines anderen Kontos l\u00e4uft auf diesem Computer\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = die solstone-App auf diesem PC koppeln\n\nk166 = fertig\n\nk167 = \"{ $label }\" kann dein Journal jetzt erreichen\n\nk168 = ein neues Ger\u00e4t kann dein Journal jetzt erreichen\n\nk169 = pr\u00fcfe auf dem anderen Ger\u00e4t, ob es dieselbe mark zeigt, und antworte dann dort. hast du es nicht gekoppelt?\n\nk170 = pr\u00fcfe auf dem anderen Ger\u00e4t, ob es dieselbe mark zeigt, und antworte dann dort. es kann dein Journal von \u00fcberall erreichen. hast du es nicht gekoppelt?\n\nk171 = wenn die solstone-App dich fragt, pr\u00fcfe, ob sie dieselbe mark zeigt, und antworte dann dort. hast du es nicht gekoppelt?\n\nk172 = dieses Ger\u00e4t konnte nicht entkoppelt werden. versuch es noch einmal, oder entferne es unter Ger\u00e4te.\n\nk173 = entkoppelt. das Ger\u00e4t kann dein Journal nicht erreichen, bis es wieder gekoppelt ist.\n\nk174 = dieses Ger\u00e4t entkoppeln\n\nk175 = dein Journal ist f\u00fcr Ger\u00e4te in deinem Netzwerk geschlossen, deshalb kann ein anderes Ger\u00e4t es noch nicht direkt erreichen. \u00f6ffne dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk, oder schalte dein privates Netzwerk ein, um von \u00fcberall zu koppeln. die solstone-App auf diesem PC kann weiterhin koppeln.\n\nk176 = Kopplungscode\n\nk177 = die Kopplung konnte nicht ge\u00f6ffnet werden\n\nk178 = scanne diesen Code oder \u00f6ffne den Kopplungslink auf dem Ger\u00e4t, das du hinzuf\u00fcgen willst.\n\nk179 = Kopplung wird ge\u00f6ffnet\u2026\n\nk180 = dieser Kopplungslink funktioniert nur f\u00fcr die solstone-App auf diesem PC. er ist kopiert, f\u00fcge ihn also in die solstone-App ein, um zu koppeln.\n\nk181 = dieser Kopplungslink funktioniert nur f\u00fcr die solstone-App auf diesem PC. kopiere ihn und f\u00fcge ihn dann in die solstone-App ein, um zu koppeln.\n\nk182 = Sicherung\n\nk183 = Ger\u00e4te\n\nk184 = Start\n\nk185 = Speicherort\n\nk186 = Laufzustand\n\nk187 = Autostart\n\nk188 = Aktualisierungen\n\nk189 = Peer-Journale\n\nk190 = journal beenden\n\nk191 = dein Journal wird gestoppt\u2026\n\nk192 = schalte dein privates Netzwerk in deinem Journal ein \u2192\n\nk193 = entfernen\n\nk194 = { $name } verliert den Zugriff auf dein Journal. du kannst es sp\u00e4ter wieder koppeln.\n\nk195 = dieses Ger\u00e4t konnte nicht entfernt werden\n\nk196 = { $name } entfernen?\n\nk197 = neu starten\n\nk198 = Laufzustand \u2192\n\nk199 = die solstone-App\n\nk200 = l\u00e4uft auf diesem PC. dein Mikrofon, dein Bildschirm und dein Computerton bleiben jeweils aus, bis du sie einschaltest.\n\nk201 = dein Journal\n\nk202 = was hier eingerichtet wird\n\nk203 = Journalordner\n\nk204 = dieser Ordner \u00fcberschneidet sich mit einem anderen Journal auf diesem PC. w\u00e4hle einen anderen Ordner.\n\nk205 = alles, was dein Journal beh\u00e4lt, bleibt in diesem Ordner, auf diesem PC.\n\nk206 = wo dein Journal liegt\n\nk207 = zum Journal in { $path } zur\u00fcckgehen\n\nk208 = dein Journal\n\nk209 = liegt auf diesem PC und beh\u00e4lt alles, was hineingeht.\n\nk210 = Anfragen an das Modell bleiben auf diesem PC. \"fortfahren\" startet den Download.\n\nk211 = gib deinen Namen als Klartext ein.\n\nk212 = gib einen Namen ein, keinen Dateipfad.\n\nk213 = gib einen Namen ein, mit dem man dich nennt, keine allgemeine Bezeichnung. dein Journal nutzt ihn, um dich von anderen zu unterscheiden.\n\nk214 = gib den Namen ein, den dein Journal verwenden soll.\n\nk215 = dein Journal verwendet ihn in Zusammenfassungen und Transkripten und um zu erkennen, welche Stimme deine ist. du kannst ihn jederzeit in den Einstellungen \u00e4ndern.\n\nk216 = dein Name\n\nk217 = Vorname oder wie du genannt wirst\n\nk218 = auf diesem PC\n\nk219 = aus einer Sicherung wiederherstellen\n\nk220 = startet automatisch, nachdem du dich an diesem PC angemeldet hast.\n\nk221 = Ersteinrichtung starten\n\nk222 = Schritt { $n } von 8\n\nk223 = die Ersteinrichtung wurde gestoppt, bevor sie fertig war.\n\nk224 = das kann eine Minute dauern.\n\nk225 = dein Journal bleibt auf diesem PC, egal, was du w\u00e4hlst. das entscheidet nur, wo das Denken stattfindet.\n\nk226 = Denken\n\nk227 = hilft deinem Journal zu verstehen, was es beh\u00e4lt. wo das geschieht, w\u00e4hlst du w\u00e4hrend der Ersteinrichtung oder sp\u00e4ter.\n\nk228 = wo findet das Denken statt?\n\nk229 = dein Journal wird eingerichtet\n\nk230 = im Datei-Explorer anzeigen\n\nk231 = Start bei der Anmeldung fehlgeschlagen\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } Byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } Bytes\n}\n\nk233 = { $value }\u00a0GB\n\nk234 = { $value }\u00a0KB\n\nk235 = { $value }\u00a0MB\n\nk236 = { $value }\u00a0TB\n\nk237 = starten\n\nk238 = Journal bei der Anmeldung starten\n\nk239 = Autostart\n\nk240 = der Status des Journals lie\u00df sich nicht lesen\n\nk241 = das Modell wird eingerichtet\n\nk242 = dieser PC wird gepr\u00fcft\n\nk243 = Modelle werden heruntergeladen\n\nk244 = dein Journal wird vorbereitet\n\nk245 = dein Journal wird gestartet\n\nk246 = stoppen\n\nk247 = journal\n\nk248 = erneut versuchen\n\nk249 = unbekannt\n\nk250 = unbenanntes Ger\u00e4t\n\nk251 = diese Aktion zur Aktualisierung konnte nicht abgeschlossen werden. versuch es noch einmal.\n\nk252 = automatisch nach Aktualisierungen suchen\n\nk253 = Aktualisierungen im Hintergrund herunterladen\n\nk254 = automatische Aktualisierungen\n\nk255 = die Journal-App wird sie im Hintergrund herunterladen, wenn diese Verbindung es erlaubt.\n\nk256 = Version { $target } ist verf\u00fcgbar\n\nk257 = erneut pr\u00fcfen\n\nk258 = jetzt pr\u00fcfen\n\nk259 = wird gepr\u00fcft\u2026\n\nk260 = Version { $downloaded } ist heruntergeladen. es wird nach einer neueren gesucht\u2026\n\nk261 = jeden Tag\n\nk262 = diese Verbindung ist getaktet, deshalb wartet der Download.\n\nk263 = diese Verbindung erlaubt keinen Hintergrunddownload. der Download wartet deshalb.\n\nk264 = diese Verbindung ist im Roaming, deshalb wartet der Download.\n\nk265 = es ist unklar, ob diese Verbindung Hintergrunddownloads erlaubt. deshalb wartet der Download.\n\nk266 = herunterladen\n\nk267 = Version { $downloaded } bleibt heruntergeladen, bis die neue fertig ist.\n\nk268 = { $target } wird heruntergeladen\n\nk269 = das Journal konnte die Pr\u00fcfung nicht abschlie\u00dfen.\n\nk270 = das Journal konnte die Pr\u00fcfung nicht abschlie\u00dfen. die heruntergeladene Aktualisierung ist noch hier.\n\nk271 = die Pr\u00fcfung ist nicht gelungen\n\nk272 = der Download wurde nicht fertig.\n\nk273 = der Download wurde nicht fertig. Version { $downloaded } ist noch heruntergeladen.\n\nk274 = der Download ist nicht gelungen\n\nk275 = die heruntergeladene Aktualisierung ist noch hier. das Journal installiert sie beim n\u00e4chsten Start der Journal-App.\n\nk276 = die heruntergeladene Aktualisierung ist nicht mehr verf\u00fcgbar. such erneut nach einer Aktualisierung.\n\nk277 = die Aktualisierung wurde nicht abgeschlossen\n\nk278 = die Aktualisierung konnte nicht starten. die heruntergeladene Aktualisierung ist noch hier.\n\nk279 = die Aktualisierung ist nicht gestartet\n\nk280 = journal { $version }\n\nk281 = wie oft\n\nk282 = jetzt installieren\n\nk283 = die Journal-App wendet die Aktualisierung an.\n\nk284 = { $downloaded } wird installiert\n\nk285 = gerade eben\n\nk286 = zuletzt gepr\u00fcft { $relative }\n\nk287 = jeden Monat\n\nk288 = noch nie nach Aktualisierungen gesucht\n\nk289 = deine Aktualisierungseinstellungen konnten nicht gespeichert werden. pr\u00fcfe die Einstellungsdatei der App und versuch es noch einmal.\n\nk290 = keine Nutzungsdaten werden gesendet. eine Pr\u00fcfung ruft die Versionsliste ab. ein Hintergrunddownload l\u00e4uft nur bei einer uneingeschr\u00e4nkten Verbindung.\n\nk291 = Version { $downloaded } ist heruntergeladen. das Journal installiert sie beim n\u00e4chsten Start der Journal-App.\n\nk292 = Pr\u00fcfung wiederholen\n\nk293 = Download wiederholen\n\nk294 = dieser Build kann nicht von selbst nach Aktualisierungen suchen.\n\nk295 = Aktualisierungen sind nicht verf\u00fcgbar\n\nk296 = das Journal ist auf dem neuesten Stand\n\nk297 = jede Woche\n\nk298 = was passiert ist\n\nk299 = deine Ger\u00e4te\n\n",
"it": "k0 = abbina un dispositivo\n\nk1 = apri un terminale\n\nk2 = non si \u00e8 spostato niente. il tuo diario \u00e8 sempre stato qui.\n\nk3 = il backup tiene al sicuro il tuo diario. configuralo dal tuo diario.\n\nk4 = backup\n\nk5 = solstone\n\nk6 = il tuo browser non si \u00e8 aperto.\n\nk7 = quando hai finito, questa finestra passa al passaggio successivo.\n\nk8 = termina la configurazione iniziale nel tuo browser\n\nk9 = annulla\n\nk10 = scegli\n\nk11 = chiudi\n\nk12 = questo \u00e8 il tuo diario\n\nk13 = continua\n\nk14 = continua nell'app di solstone\n\nk15 = copiato \u2713\n\nk16 = copiato\n\nk17 = copia\n\nk18 = non \u00e8 stato possibile copiare. seleziona il testo e copialo.\n\nk19 = copia il link di abbinamento\n\nk20 = scade tra { $time }\n\nk21 = abbina un dispositivo e entra nel tuo diario.\n\nk22 = ancora nessun dispositivo\n\nk23 = non \u00e8 stato possibile caricare i tuoi dispositivi\n\nk24 = caricamento dei dispositivi in corso\u2026\n\nk25 = avvia il diario, poi riprova.\n\nk26 = il tuo diario non \u00e8 in esecuzione\n\nk27 = un altro diario\n\nk28 = dispositivi\n\nk29 = spazio occupato\n\nk30 = non in esecuzione\n\nk31 = non in esecuzione\n\nk32 = in esecuzione\n\nk33 = avvio in corso\u2026\n\nk34 = fermato\n\nk35 = arresto in corso\u2026\n\nk36 = scarica l'app di solstone per windows\n\nk37 = { $done } di { $total }\n\nk38 = task_installed deve essere un booleano\n\nk39 = il diario non ha detto perch\u00e9\n\nk40 = non \u00e8 stato possibile eseguire { \"solstone journal\" }: { $error }\n\nk41 = non \u00e8 stato possibile eseguire il comando journal. riprova.\n\nk42 = quel scaricamento non \u00e8 quello sullo schermo\n\nk43 = intento di flusso sconosciuto { $intent }\n\nk44 = quella cartella non c'\u00e8\n\nk45 = non \u00e8 stato possibile aprire la finestra di selezione della cartella. riprova.\n\nk46 = scegli dove si trova il tuo diario\n\nk47 = la configurazione iniziale \u00e8 gi\u00e0 iniziata nell'app di solstone. aprila per completarla.\n\nk48 = non \u00e8 stato possibile saltare la configurazione iniziale dell'app. esci dall'app del diario e riaprila per controllare la configurazione iniziale.\n\nk49 = non \u00e8 stato possibile continuare nell'app di solstone. riprova.\n\nk50 = l'immagine dell'icona non \u00e8 in byte\n\nk51 = troppe immagini di icona\n\nk52 = non ci sono immagini di icona\n\nk53 = non c'\u00e8 un'immagine di icona\n\nk54 = nessuna dimensione di icona\n\nk55 = l'immagine di icona da { $side } px non \u00e8 un PNG da { $side } px\n\nk56 = dimensione di icona inattesa { $side }\n\nk57 = quello non \u00e8 l'indirizzo del tuo diario\n\nk58 = il diario non risponde\n\nk59 = il tuo diario ha risposto { $status }\n\nk60 = il tuo diario non ha risposto come previsto. riprova.\n\nk61 = quella marca non \u00e8 quella sullo schermo\n\nk62 = un'altra azione \u00e8 gi\u00e0 in corso. attendi che finisca, poi riprova.\n\nk63 = l'app non apre quella pagina\n\nk64 = quello non \u00e8 un link di abbinamento\n\nk65 = manca il parametro \"on\"\n\nk66 = non \u00e8 stato possibile salvare l'elenco dei tuoi diari. controlla il file delle impostazioni dell'app e riprova.\n\nk67 = destinazione di reindirizzamento inattesa\n\nk68 = richiesta sconosciuta { $command }\n\nk69 = { $method } { $path } non \u00e8 una route del diario che l'app usa\n\nk70 = a questo PC manca Microsoft Edge WebView2 Runtime. installa WebView2 Runtime da Microsoft, poi riapri journal.\n\nk71 = le azioni native di configurazione iniziale non sono disponibili in questa build\n\nk72 = termina la configurazione iniziale nell'app di solstone prima di cambiare diario.\n\nk73 = non \u00e8 stato possibile controllare lo stato della configurazione iniziale dell'app, quindi ora non puoi cambiare diario. chiudi e riapri l'app del diario per controllare di nuovo. se resta bloccato, contatta il supporto.\n\nk74 = JSON dei testi di configurazione non valido: { $error }\n\nk75 = la sequenza di configurazione iniziale non \u00e8 disponibile in questa build\n\nk76 = avvio della configurazione non riuscito: { $error }\n\nk77 = non \u00e8 stato possibile avviare la configurazione iniziale. riprova.\n\nk78 = non \u00e8 stato possibile leggere lo stato di configurazione iniziale del diario\n\nk79 = la configurazione iniziale non \u00e8 finita\n\nk80 = la configurazione iniziale non \u00e8 finita: { $error }\n\nk81 = windows non \u00e8 riuscito ad aprire { $target }\n\nk82 = non \u00e8 stato possibile aprire quella cartella.\n\nk83 = non \u00e8 stato possibile aprire l'elenco delle app di avvio (errore di windows { $opened })\n\nk84 = non \u00e8 stato possibile aprire l'elenco di avvio. riprova.\n\nk85 = non \u00e8 stato possibile modificare l'elenco delle app di avvio (errore di windows { $result })\n\nk86 = non \u00e8 stato possibile modificare l'elenco di avvio. riprova.\n\nk87 = il diario non ha riportato nessuno stato\n\nk88 = schema di stato inatteso { $schema }\n\nk89 = non \u00e8 stato possibile salvare questo passo. riprova.\n\nk90 = non \u00e8 stato possibile aprire un terminale: { $error }\n\nk91 = non \u00e8 stato possibile aprire un terminale. riprova.\n\nk92 = scelta di ragionamento sconosciuta\n\nk93 = il ragionamento in locale non \u00e8 disponibile su questo dispositivo\n\nk94 = non \u00e8 stato possibile aprire la finestra dell'app del diario.{ \"\\u000a\" }{ $reason }\n\nk95 = non \u00e8 stato possibile aprire la finestra dell'app del diario. riavvia l'app del diario e riprova.\n\nk96 = stato\n\nk97 = in esecuzione\n\nk98 = questa app mantiene in funzione il tuo diario su questo PC. il diario vero e proprio si apre nel tuo browser.\n\nk99 = il tuo diario, a colpo d'occhio\n\nk100 = diario trovato\n\nk101 = ultima connessione: { $relative }\n\nk102 = ultima connessione: proprio ora\n\nk103 = ultima connessione: proprio ora \u00b7 abbinato: { $date }\n\nk104 = ultima connessione: { $relative } \u00b7 abbinato: { $date }\n\nk105 = ultima connessione sconosciuta\n\nk106 = ultima connessione sconosciuta \u00b7 abbinato: { $date }\n\nk107 = apri un nuovo link di abbinamento per abbinare un dispositivo.\n\nk108 = link di abbinamento scaduto\n\nk109 = posizione\n\nk110 = per cambiare diario, completa la configurazione iniziale nell'app di solstone oppure salta quel passaggio. puoi abbinare l'app pi\u00f9 tardi in dispositivi.\n\nk111 = salta la configurazione iniziale dell'app\n\nk112 = la configurazione iniziale si ferma.\n\nk113 = se ripristini l\u00ec il backup di questo diario, il nuovo diario ne prende in carico la gestione. questo diario smette di fare il backup finch\u00e9 non lo riattivi.\n\nk114 = altri diari su questo PC\n\nk115 = entrambi hanno la stessa marca, cos\u00ec i tuoi dispositivi si connettono a quello che \u00e8 in esecuzione.\n\nk116 = quello in { $path } condivide questo backup cifrato operato da sol pbc, e solo uno pu\u00f2 usarlo. se questo diario smette di fare il backup, attivalo di nuovo in backup.\n\nk117 = avvia un nuovo diario\n\nk118 = il tuo diario in { $path } si ferma e resta l\u00ec, invariato. poi inizia la configurazione iniziale, dove puoi ripristinare da un backup.\n\nk119 = avviare un nuovo diario?\n\nk120 = il tuo diario si ferma e resta invariato nella sua cartella. durante la configurazione iniziale puoi ripristinare da un backup. puoi tornare a questo diario da qui.\n\nk121 = passa\n\nk122 = il tuo diario in { $path } si ferma e resta l\u00ec, invariato. puoi tornare a questo diario da qui.\n\nk123 = passare al diario in { $path }?\n\nk124 = passa a questo diario\n\nk125 = creiamo il tuo diario su questo PC\n\nk126 = rimuovi PIN del pannello\n\nk127 = i tuoi ricordi restano nel tuo diario. il pannello si aprir\u00e0 senza PIN su ogni dispositivo.\n\nk128 = rimuovi PIN\n\nk129 = non \u00e8 stato possibile rimuovere il PIN del pannello. riprova.\n\nk130 = il PIN del pannello \u00e8 disattivato.\n\nk131 = rimuovere il PIN del pannello?\n\nk132 = il tuo diario, non ancora configurato\n\nk133 = { $first }, { $second }\u202f\u00b7\u202f{ $words }\n\nk134 = tuo\u00b7diario\n\nk135 = la marca del tuo diario, non disponibile in questo momento\n\nk136 = marca\u00b7non disponibile\n\nk137 = download in corso\u2026\n\nk138 = ripara o reinstalla l'app del diario, poi riavvia il tuo diario.\n\nk139 = chiudere il tuo diario ai dispositivi sulla tua rete? qualsiasi dispositivo connesso ora sulla tua rete si disconnetter\u00e0.\n\nk140 = chiudi ai dispositivi sulla tua rete\n\nk141 = chiuso ai dispositivi sulla tua rete\n\nk142 = l'app di solstone su questo PC pu\u00f2 ancora abbinarsi da qui. anche un altro dispositivo pu\u00f2 farlo quando la tua rete privata \u00e8 attiva. per abbinare un telefono o un altro computer tramite la tua rete, apri il diario ai dispositivi su quella rete.\n\nk143 = l'app di solstone su questo PC pu\u00f2 ancora abbinarsi da qui. anche un altro dispositivo pu\u00f2 farlo quando la tua rete privata \u00e8 attiva. per abbinare un telefono o un altro computer tramite la tua rete, apri il diario ai dispositivi su quella rete. windows potrebbe chiederti se journal pu\u00f2 usare la rete. con un account standard, deve autorizzarlo un amministratore.\n\nk144 = non \u00e8 stato possibile modificare l'accesso al tuo diario per i dispositivi sulla tua rete. riprova.\n\nk145 = non \u00e8 stato possibile controllare se il tuo diario \u00e8 aperto ai dispositivi sulla tua rete.\n\nk146 = i dispositivi non possono connettersi al tuo diario in questo momento.\n\nk147 = aperto ai dispositivi sulla tua rete\n\nk148 = il tuo diario resta aperto ai dispositivi sulla tua rete mentre \"agenti sulla tua rete\" \u00e8 attivo.\n\nk149 = il tuo diario resta aperto ai dispositivi sulla tua rete mentre \"agenti sulla tua rete\" \u00e8 attivo. se windows non ti ha chiesto il permesso e un dispositivo continua a non riuscire a connettersi al tuo diario, \u00e8 possibile che una scelta precedente in windows blocchi journal. un amministratore pu\u00f2 consentire l'accesso in Sicurezza di Windows \u203a Firewall & protezione rete \u203a Consenti app tramite firewall.\n\nk150 = apri ai dispositivi sulla tua rete\n\nk151 = i dispositivi sulla stessa rete possono abbinarsi direttamente con il tuo diario.\n\nk152 = i dispositivi sulla stessa rete possono abbinarsi direttamente con il tuo diario. se windows non ti ha chiesto il permesso e un dispositivo continua a non riuscire a connettersi al tuo diario, \u00e8 possibile che una scelta precedente in windows blocchi journal. un amministratore pu\u00f2 consentire l'accesso in Sicurezza di Windows \u203a Firewall & protezione rete \u203a Consenti app tramite firewall.\n\nk153 = il tuo diario resta aperto ai dispositivi sulla tua rete finch\u00e9 \"agenti sulla tua rete\" \u00e8 attivo. l'accesso si chiude quando disattivi l'opzione nella sezione agenti del diario.\n\nk154 = il tuo diario resta aperto ai dispositivi sulla tua rete finch\u00e9 \"agenti sulla tua rete\" \u00e8 attivo. l'accesso si chiude quando disattivi l'opzione nella sezione agenti del diario. se windows non ti ha chiesto il permesso e un dispositivo continua a non riuscire a connettersi al tuo diario, \u00e8 possibile che una scelta precedente in windows blocchi journal. un amministratore pu\u00f2 consentire l'accesso in Sicurezza di Windows \u203a Firewall & protezione rete \u203a Consenti app tramite firewall.\n\nk155 = mai connesso\n\nk156 = mai connesso \u00b7 abbinato { $date }\n\nk157 = apri il backup\n\nk158 = apri la pagina di configurazione iniziale\n\nk159 = apri un nuovo link di abbinamento\n\nk160 = apri il tuo diario\n\nk161 = try opening the page again\n\nk162 = su un computer pu\u00f2 funzionare un solo diario alla volta. qui un altro account ha gi\u00e0 avviato il suo. il tuo potr\u00e0 avviarsi quando chi usa quell'account fermer\u00e0 il diario o uscir\u00e0 dalla sessione di windows.\n\nk163 = il diario di un altro account \u00e8 in esecuzione su questo computer\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = abbina l'app di solstone su questo PC\n\nk166 = fatto\n\nk167 = \"{ $label }\" ora pu\u00f2 connettersi al tuo diario\n\nk168 = un nuovo dispositivo ora pu\u00f2 connettersi al tuo diario\n\nk169 = su quel dispositivo, controlla che mostri la stessa marca, poi rispondi l\u00ec. non l'hai abbinato?\n\nk170 = su quel dispositivo, controlla che mostri la stessa marca, poi rispondi l\u00ec. pu\u00f2 connettersi al tuo diario da qualsiasi luogo. non l'hai abbinato?\n\nk171 = se l'app di solstone chiede, controlla che mostri la stessa marca, poi rispondi l\u00ec. non l'hai abbinato?\n\nk172 = non \u00e8 stato possibile dissociare questo dispositivo. riprova, oppure rimuovilo da dispositivi.\n\nk173 = dissociato. il dispositivo non pu\u00f2 connettersi al tuo diario finch\u00e9 non viene abbinato di nuovo.\n\nk174 = dissocia questo dispositivo\n\nk175 = il tuo diario \u00e8 chiuso ai dispositivi sulla tua rete, quindi un altro dispositivo non pu\u00f2 ancora connettersi direttamente a esso. apri il tuo diario ai dispositivi sulla tua rete, oppure attiva la tua rete privata per abbinare da qualsiasi luogo. l'app di solstone su questo PC pu\u00f2 ancora abbinarsi.\n\nk176 = codice di abbinamento\n\nk177 = non \u00e8 stato possibile aprire l'abbinamento\n\nk178 = scansiona questo codice o apri il link di abbinamento sul dispositivo che vuoi aggiungere.\n\nk179 = apertura dell'abbinamento in corso\u2026\n\nk180 = questo link di abbinamento funziona solo per l'app di solstone su questo PC. \u00e8 copiato, quindi incollalo nell'app di solstone per abbinare.\n\nk181 = questo link di abbinamento funziona solo per l'app di solstone su questo PC. copialo, poi incollalo nell'app di solstone per abbinare.\n\nk182 = backup\n\nk183 = dispositivi\n\nk184 = inizio\n\nk185 = posizione\n\nk186 = stato di esecuzione\n\nk187 = avvio\n\nk188 = aggiornamenti\n\nk189 = diari collegati\n\nk190 = esci da journal\n\nk191 = arresto del tuo diario in corso\u2026\n\nk192 = attiva la tua rete privata nel tuo diario \u2192\n\nk193 = rimuovi\n\nk194 = { $name } perde l'accesso al tuo diario. puoi abbinarlo di nuovo pi\u00f9 tardi.\n\nk195 = non \u00e8 stato possibile rimuovere questo dispositivo\n\nk196 = rimuovere { $name }?\n\nk197 = riavvia\n\nk198 = stato di esecuzione \u2192\n\nk199 = l'app di solstone\n\nk200 = \u00e8 in esecuzione su questo PC. il tuo microfono, il tuo schermo e l'audio del tuo computer restano disattivati finch\u00e9 non li attivi.\n\nk201 = il tuo diario\n\nk202 = che cosa configura\n\nk203 = cartella del diario\n\nk204 = questa cartella si sovrappone a quella di un altro diario su questo PC. scegli un'altra cartella.\n\nk205 = tutto ci\u00f2 che il tuo diario tiene resta in questa cartella, su questo PC.\n\nk206 = dove si trova il tuo diario\n\nk207 = torna al diario in { $path }\n\nk208 = il tuo diario\n\nk209 = si trova su questo PC e tiene tutto ci\u00f2 che ci entra.\n\nk210 = le richieste al modello restano su questo PC. \"continua\" avvia il download.\n\nk211 = inserisci il tuo nome come testo semplice.\n\nk212 = inserisci un nome, non un percorso di file.\n\nk213 = inserisci un nome con cui ti fai chiamare, non un'etichetta generica. il tuo diario lo usa per distinguerti dagli altri.\n\nk214 = inserisci il nome che vuoi che il tuo diario usi.\n\nk215 = il tuo diario lo usa nei riepiloghi e nelle trascrizioni, e per capire qual \u00e8 la tua voce. puoi cambiarlo in qualsiasi momento nelle impostazioni.\n\nk216 = il tuo nome\n\nk217 = nome, o come preferisci che ti chiamino\n\nk218 = su questo PC\n\nk219 = ripristina da un backup\n\nk220 = si avvia automaticamente dopo che accedi a questo PC.\n\nk221 = avvia la configurazione iniziale\n\nk222 = passo { $n } di 8\n\nk223 = la configurazione iniziale si \u00e8 fermata prima di finire.\n\nk224 = pu\u00f2 volerci un minuto.\n\nk225 = il tuo diario resta su questo PC qualunque cosa tu scelga. questo decide solo dove avviene il ragionamento.\n\nk226 = ragionamento\n\nk227 = aiuta il tuo diario a dare un senso a ci\u00f2 che tiene. scegli dove, durante la configurazione iniziale o pi\u00f9 tardi.\n\nk228 = dove avviene il ragionamento?\n\nk229 = configurazione del tuo diario in corso\n\nk230 = mostra in Esplora file\n\nk231 = avvio all'accesso non riuscito\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n    [many] { NUMBER($quantity, useGrouping: 0) } di byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } byte\n}\n\nk233 = { $value }\u00a0GB\n\nk234 = { $value }\u00a0KB\n\nk235 = { $value }\u00a0MB\n\nk236 = { $value }\u00a0TB\n\nk237 = avvia\n\nk238 = avvia il diario quando accedi\n\nk239 = avvio\n\nk240 = non \u00e8 stato possibile leggere lo stato del diario\n\nk241 = configurazione del modello in corso\n\nk242 = controllo di questo PC in corso\n\nk243 = download dei modelli in corso\n\nk244 = preparazione del tuo diario in corso\n\nk245 = avvio del tuo diario in corso\n\nk246 = ferma\n\nk247 = journal\n\nk248 = riprova\n\nk249 = sconosciuto\n\nk250 = dispositivo senza nome\n\nk251 = non \u00e8 stato possibile completare quell'azione di aggiornamento. riprova.\n\nk252 = cerca aggiornamenti automaticamente\n\nk253 = scarica gli aggiornamenti in secondo piano\n\nk254 = aggiornamenti automatici\n\nk255 = l'app del diario la scaricher\u00e0 in secondo piano quando questa connessione lo consente.\n\nk256 = la versione { $target } \u00e8 disponibile\n\nk257 = controlla di nuovo\n\nk258 = controlla ora\n\nk259 = controllo in corso\u2026\n\nk260 = la versione { $downloaded } \u00e8 stata scaricata. ricerca di una versione pi\u00f9 recente in corso\u2026\n\nk261 = ogni giorno\n\nk262 = questa connessione \u00e8 a consumo, quindi lo scaricamento \u00e8 in attesa.\n\nk263 = questa connessione non consente il download in secondo piano. il download resta in attesa.\n\nk264 = questa connessione \u00e8 in roaming, quindi il download \u00e8 in attesa.\n\nk265 = non \u00e8 chiaro se la connessione consenta i download in secondo piano. il download resta in attesa.\n\nk266 = scarica\n\nk267 = la versione { $downloaded } resta scaricata finch\u00e9 il download della nuova versione non \u00e8 completo.\n\nk268 = download di { $target } in corso\n\nk269 = il diario non \u00e8 riuscito a finire il controllo.\n\nk270 = il diario non \u00e8 riuscito a finire il controllo. l'aggiornamento scaricato \u00e8 ancora qui.\n\nk271 = il controllo non \u00e8 riuscito\n\nk272 = il download non \u00e8 stato completato.\n\nk273 = il download non \u00e8 stato completato. la versione { $downloaded } \u00e8 ancora scaricata.\n\nk274 = il download non \u00e8 riuscito\n\nk275 = l'aggiornamento scaricato \u00e8 ancora qui. il diario lo installa al prossimo avvio dell'app del diario.\n\nk276 = l'aggiornamento scaricato non \u00e8 pi\u00f9 disponibile. controlla di nuovo se ci sono aggiornamenti.\n\nk277 = l'aggiornamento non \u00e8 finito\n\nk278 = non \u00e8 stato possibile avviare l'aggiornamento. l'aggiornamento scaricato \u00e8 ancora qui.\n\nk279 = l'aggiornamento non si \u00e8 avviato\n\nk280 = journal\u00a0{ $version }\n\nk281 = ogni quanto\n\nk282 = installa ora\n\nk283 = l'app del diario sta applicando l'aggiornamento.\n\nk284 = installazione di { $downloaded } in corso\n\nk285 = proprio ora\n\nk286 = ultimo controllo { $relative }\n\nk287 = ogni mese\n\nk288 = aggiornamenti mai cercati\n\nk289 = non \u00e8 stato possibile salvare le impostazioni di aggiornamento. controlla il file delle impostazioni dell'app e riprova.\n\nk290 = non vengono inviati dati di utilizzo. un controllo recupera l'elenco delle versioni. uno scaricamento in secondo piano avviene solo su una connessione non limitata.\n\nk291 = la versione { $downloaded } \u00e8 scaricata. il diario la installa al prossimo avvio dell'app del diario.\n\nk292 = riprova il controllo\n\nk293 = riprova lo scaricamento\n\nk294 = questa build non pu\u00f2 cercare aggiornamenti da sola.\n\nk295 = gli aggiornamenti non sono disponibili\n\nk296 = il diario \u00e8 aggiornato\n\nk297 = ogni settimana\n\nk298 = cos'\u00e8 successo\n\nk299 = i tuoi dispositivi\n\n",
"te": "k0 = \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk1 = \u0c1f\u0c30\u0c4d\u0c2e\u0c3f\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk2 = \u0c0f\u0c2e\u0c40 \u0c24\u0c30\u0c32\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c42 \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c47 \u0c09\u0c02\u0c26\u0c3f.\n\nk3 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c15\u0c3e\u0c2a\u0c3e\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk4 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\n\nk5 = solstone\n\nk6 = \u0c2e\u0c40 \u0c2c\u0c4d\u0c30\u0c4c\u0c1c\u0c30\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c26\u0c41.\n\nk7 = \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c38\u0c3f\u0c28 \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c08 \u0c35\u0c3f\u0c02\u0c21\u0c4b \u0c24\u0c26\u0c41\u0c2a\u0c30\u0c3f \u0c26\u0c36\u0c15\u0c41 \u0c35\u0c46\u0c33\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk8 = \u0c2e\u0c40 \u0c2c\u0c4d\u0c30\u0c4c\u0c1c\u0c30\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2e\u0c41\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk9 = \u0c30\u0c26\u0c4d\u0c26\u0c41 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk10 = \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c02\u0c21\u0c3f\n\nk11 = \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk12 = \u0c07\u0c26\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk13 = \u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk14 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk15 = \u0c15\u0c3e\u0c2a\u0c40 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f \u2713\n\nk16 = \u0c15\u0c3e\u0c2a\u0c40 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk17 = \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk18 = \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c35\u0c1a\u0c28\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c3f \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk19 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk20 = { $time } \u0c32\u0c4b \u0c17\u0c21\u0c41\u0c35\u0c41 \u0c2e\u0c41\u0c17\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f\n\nk21 = \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c05\u0c26\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b \u0c1a\u0c47\u0c30\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk22 = \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c32\u0c47\u0c35\u0c41\n\nk23 = \u0c2e\u0c40 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c28\u0c41 \u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk24 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c3f\u2026\n\nk25 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk26 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk27 = \u0c2e\u0c30\u0c4b \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk28 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41\n\nk29 = \u0c21\u0c3f\u0c38\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b \u0c35\u0c3e\u0c21\u0c3f\u0c28 \u0c38\u0c4d\u0c25\u0c32\u0c02\n\nk30 = \u0c28\u0c21\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk31 = \u0c28\u0c21\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk32 = \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk33 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk34 = \u0c06\u0c17\u0c3f\u0c02\u0c26\u0c3f\n\nk35 = \u0c06\u0c17\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk36 = windows \u0c15\u0c4b\u0c38\u0c02 solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk37 = { $done } / { $total }\n\nk38 = task_installed \u0c2c\u0c42\u0c32\u0c3f\u0c2f\u0c28\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c21\u0c3e\u0c32\u0c3f\n\nk39 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c02\u0c26\u0c41\u0c15\u0c4b \u0c1a\u0c46\u0c2a\u0c4d\u0c2a\u0c32\u0c47\u0c26\u0c41\n\nk40 = { \"solstone journal\" } \u0c28\u0c21\u0c2a\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f: { $error }\n\nk41 = journal \u0c15\u0c2e\u0c3e\u0c02\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c28\u0c21\u0c2a\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk42 = \u0c06 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c40\u0c28\u0c4d\u200c\u0c2a\u0c48 \u0c09\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c15\u0c3e\u0c26\u0c41\n\nk43 = \u0c2b\u0c4d\u0c32\u0c4b \u0c07\u0c02\u0c1f\u0c46\u0c02\u0c1f\u0c4d { $intent } \u0c17\u0c41\u0c30\u0c4d\u0c24\u0c3f\u0c02\u0c1a\u0c2c\u0c21\u0c32\u0c47\u0c26\u0c41\n\nk44 = \u0c06 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c32\u0c47\u0c26\u0c41\n\nk45 = \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d \u0c2a\u0c3f\u0c15\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk46 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c4b \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c02\u0c21\u0c3f\n\nk47 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c07\u0c2a\u0c4d\u0c2a\u0c1f\u0c3f\u0c15\u0c47 \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk48 = \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c26\u0c3e\u0c1f\u0c35\u0c47\u0c2f\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c38\u0c46\u0c1f\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c15\u0c4d\u0c35\u0c3f\u0c1f\u0c4d \u0c1a\u0c47\u0c38\u0c3f \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk49 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk50 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c02 \u0c2c\u0c48\u0c1f\u0c4d\u200c\u0c32 \u0c30\u0c42\u0c2a\u0c02\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk51 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c3e\u0c32\u0c41 \u0c0e\u0c15\u0c4d\u0c15\u0c41\u0c35\n\nk52 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c3e\u0c32\u0c41 \u0c32\u0c47\u0c35\u0c41\n\nk53 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk54 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c2a\u0c30\u0c3f\u0c2e\u0c3e\u0c23\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk55 = { $side } px \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c02 { $side } px PNG \u0c15\u0c3e\u0c26\u0c41\n\nk56 = \u0c0a\u0c39\u0c3f\u0c02\u0c1a\u0c28\u0c3f \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c2a\u0c30\u0c3f\u0c2e\u0c3e\u0c23\u0c02 { $side }\n\nk57 = \u0c05\u0c26\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c1a\u0c3f\u0c30\u0c41\u0c28\u0c3e\u0c2e\u0c3e \u0c15\u0c3e\u0c26\u0c41\n\nk58 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk59 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d { $status } \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c1a\u0c4d\u0c1a\u0c3f\u0c02\u0c26\u0c3f\n\nk60 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c36\u0c3f\u0c02\u0c1a\u0c3f\u0c28 \u0c35\u0c3f\u0c27\u0c02\u0c17\u0c3e \u0c38\u0c4d\u0c2a\u0c02\u0c26\u0c3f\u0c02\u0c1a\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk61 = \u0c06 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c40\u0c28\u0c4d\u200c\u0c2a\u0c48 \u0c09\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c15\u0c3e\u0c26\u0c41\n\nk62 = \u0c2e\u0c30\u0c4b \u0c1a\u0c30\u0c4d\u0c2f \u0c07\u0c2a\u0c4d\u0c2a\u0c1f\u0c3f\u0c15\u0c47 \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f. \u0c05\u0c26\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c2f\u0c4d\u0c2f\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk63 = \u0c06 \u0c2a\u0c47\u0c1c\u0c40 \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c47\u0c26\u0c3f \u0c15\u0c3e\u0c26\u0c41\n\nk64 = \u0c05\u0c26\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c15\u0c3e\u0c26\u0c41\n\nk65 = on \u0c2a\u0c30\u0c3e\u0c2e\u0c40\u0c1f\u0c30\u0c4d \u0c32\u0c47\u0c26\u0c41\n\nk66 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c38\u0c47\u0c35\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c32 \u0c2b\u0c48\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk67 = \u0c0a\u0c39\u0c3f\u0c02\u0c1a\u0c28\u0c3f \u0c30\u0c40\u0c21\u0c48\u0c30\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c17\u0c2e\u0c4d\u0c2f\u0c02\n\nk68 = \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c28\u0c3f \u0c05\u0c2d\u0c4d\u0c2f\u0c30\u0c4d\u0c25\u0c28 { $command }\n\nk69 = { $method } { $path } \u0c2f\u0c3e\u0c2a\u0c4d \u0c35\u0c3e\u0c21\u0c47 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c3e\u0c30\u0c4d\u0c17\u0c02 \u0c15\u0c3e\u0c26\u0c41\n\nk70 = \u0c08 PC \u0c32\u0c4b Microsoft Edge WebView2 Runtime \u0c32\u0c47\u0c26\u0c41. Microsoft \u0c28\u0c41\u0c02\u0c21\u0c3f WebView2 Runtime \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 journal \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk71 = \u0c08 \u0c2c\u0c3f\u0c32\u0c4d\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c25\u0c3e\u0c28\u0c3f\u0c15 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c30\u0c4d\u0c2f\u0c32\u0c41 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c35\u0c41\n\nk72 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c47 \u0c2e\u0c41\u0c02\u0c26\u0c41 solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk73 = \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\u0c28\u0c3f \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c2a\u0c4d\u0c30\u0c38\u0c4d\u0c24\u0c41\u0c24\u0c02 \u0c2e\u0c40\u0c30\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c28\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c32\u0c47\u0c30\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2e\u0c42\u0c38\u0c3f \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f. \u0c07\u0c26\u0c3f \u0c07\u0c02\u0c15\u0c3e \u0c32\u0c3e\u0c15\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c1f\u0c47, \u0c38\u0c2a\u0c4b\u0c30\u0c4d\u0c1f\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c02\u0c2a\u0c4d\u0c30\u0c26\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk74 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c35\u0c1a\u0c28\u0c02 \u0c09\u0c28\u0c4d\u0c28 JSON \u0c1a\u0c46\u0c32\u0c4d\u0c32\u0c26\u0c41: { $error }\n\nk75 = \u0c08 \u0c2c\u0c3f\u0c32\u0c4d\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c15\u0c4d\u0c30\u0c2e\u0c02 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk76 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f: { $error }\n\nk77 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk78 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\u0c28\u0c3f \u0c1a\u0c26\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk79 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk80 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41: { $error }\n\nk81 = windows { $target } \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk82 = \u0c06 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41.\n\nk83 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41 (windows \u0c32\u0c4b\u0c2a\u0c02 { $opened })\n\nk84 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk85 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41 (windows \u0c32\u0c4b\u0c2a\u0c02 { $result })\n\nk86 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk87 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u0c1a\u0c46\u0c2a\u0c4d\u0c2a\u0c32\u0c47\u0c26\u0c41\n\nk88 = \u0c0a\u0c39\u0c3f\u0c02\u0c1a\u0c28\u0c3f \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u0c38\u0c4d\u0c15\u0c40\u0c2e\u0c3e { $schema }\n\nk89 = \u0c08 \u0c26\u0c36\u0c28\u0c41 \u0c38\u0c47\u0c35\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk90 = \u0c1f\u0c30\u0c4d\u0c2e\u0c3f\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f: { $error }\n\nk91 = \u0c1f\u0c30\u0c4d\u0c2e\u0c3f\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk92 = \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c28\u0c3f \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c02\u0c2a\u0c3f\u0c15\n\nk93 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c32\u0c4b\u0c15\u0c32\u0c4d \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk94 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c28 \u0c35\u0c3f\u0c02\u0c21\u0c4b \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f.{ \"\\u000a\" }{ $reason }\n\nk95 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c28 \u0c35\u0c3f\u0c02\u0c21\u0c4b\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c38\u0c3f \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk96 = \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\n\nk97 = \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk98 = \u0c08 \u0c2f\u0c3e\u0c2a\u0c4d \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c08 PC \u0c32\u0c4b \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c42 \u0c09\u0c02\u0c1a\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c2c\u0c4d\u0c30\u0c4c\u0c1c\u0c30\u0c4d\u200c\u0c32\u0c4b \u0c24\u0c46\u0c30\u0c41\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk99 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c12\u0c15\u0c4d\u0c15 \u0c1a\u0c42\u0c2a\u0c41\u0c32\u0c4b\n\nk100 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c4a\u0c30\u0c3f\u0c15\u0c3f\u0c02\u0c26\u0c3f\n\nk101 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: { $relative }\n\nk102 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c47\n\nk103 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c47 \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk104 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: { $relative } \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk105 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c4b \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41\n\nk106 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c4b \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41 \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk107 = \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk108 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c17\u0c21\u0c41\u0c35\u0c41 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk109 = \u0c38\u0c4d\u0c25\u0c3e\u0c28\u0c02\n\nk110 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c28\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f, solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f \u0c32\u0c47\u0c26\u0c3e \u0c06 \u0c26\u0c36\u0c28\u0c41 \u0c26\u0c3e\u0c1f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c35\u0c3f\u0c2d\u0c3e\u0c17\u0c02\u0c32\u0c4b \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk111 = \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c26\u0c3e\u0c1f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk112 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c06\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk113 = \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c47, \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c28 \u0c06\u0c27\u0c40\u0c28\u0c02\u0c32\u0c4b\u0c15\u0c3f \u0c24\u0c40\u0c38\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c38\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c02 \u0c06\u0c2a\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk114 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f \u0c07\u0c24\u0c30 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c41\n\nk115 = \u0c30\u0c46\u0c02\u0c21\u0c3f\u0c02\u0c1f\u0c3f\u0c15\u0c40 \u0c12\u0c15\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c09\u0c02\u0c26\u0c3f. \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c0f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c1f\u0c47 \u0c2e\u0c40 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c47 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c3e\u0c2f\u0c3f.\n\nk116 = { $path } \u0c32\u0c4b\u0c28\u0c3f\u0c26\u0c3f sol pbc \u0c28\u0c21\u0c3f\u0c2a\u0c47 \u0c08 \u0c0e\u0c28\u0c4d\u200c\u0c15\u0c4d\u0c30\u0c3f\u0c2a\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c38\u0c3f\u0c28 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f, \u0c12\u0c15\u0c1f\u0c47 \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c35\u0c3e\u0c21\u0c17\u0c32\u0c26\u0c41. \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c06\u0c17\u0c3f\u0c24\u0c47, \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk117 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk118 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c3f, \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c2e\u0c3e\u0c30\u0c15\u0c41\u0c02\u0c21\u0c3e \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2e\u0c4a\u0c26\u0c32\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f, \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk119 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c3e\u0c32\u0c3e?\n\nk120 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c3f, \u0c26\u0c3e\u0c28\u0c3f \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c32\u0c4b \u0c2e\u0c3e\u0c30\u0c15\u0c41\u0c02\u0c21\u0c3e \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c38\u0c46\u0c1f\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41, \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c24\u0c3f\u0c30\u0c3f\u0c17\u0c3f \u0c30\u0c3e\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk121 = \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c02\u0c21\u0c3f\n\nk122 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c3f, \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c2e\u0c3e\u0c30\u0c15\u0c41\u0c02\u0c21\u0c3e \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c24\u0c3f\u0c30\u0c3f\u0c17\u0c3f \u0c30\u0c3e\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk123 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c3e\u0c32\u0c3e?\n\nk124 = \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c02\u0c21\u0c3f\n\nk125 = \u0c08 PC \u0c32\u0c4b \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c43\u0c37\u0c4d\u0c1f\u0c3f\u0c26\u0c4d\u0c26\u0c3e\u0c02\n\nk126 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk127 = \u0c2e\u0c40 \u0c1c\u0c4d\u0c1e\u0c3e\u0c2a\u0c15\u0c3e\u0c32\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c3e\u0c2f\u0c3f. \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c32\u0c47\u0c15\u0c41\u0c02\u0c21\u0c3e\u0c28\u0c47 \u0c24\u0c46\u0c30\u0c41\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk128 = PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk129 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk130 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c06\u0c2b\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c02\u0c26\u0c3f.\n\nk131 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c3e\u0c32\u0c3e?\n\nk132 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d, \u0c07\u0c02\u0c15\u0c3e \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = \u0c2e\u0c40\u00b7\u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk135 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d, \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk136 = \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d\u00b7\u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk137 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk138 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2c\u0c3e\u0c17\u0c41\u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk139 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c3e\u0c32\u0c3e? \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c28\u0c4d\u0c28 \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c21\u0c3f\u0c38\u0c4d\u200c\u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk140 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk141 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c42\u0c38\u0c3f \u0c09\u0c02\u0c26\u0c3f\n\nk142 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c26\u0c41, \u0c2e\u0c40 \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c06\u0c28\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c3e\u0c15 \u0c2e\u0c30\u0c4b \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c15\u0c42\u0c21\u0c3e. \u0c2e\u0c40 \u0c38\u0c4a\u0c02\u0c24 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c2b\u0c4b\u0c28\u0c4d \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c30\u0c4b \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f, \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c06 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk143 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c26\u0c41, \u0c2e\u0c40 \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c06\u0c28\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c3e\u0c15 \u0c2e\u0c30\u0c4b \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c15\u0c42\u0c21\u0c3e. \u0c2e\u0c40 \u0c38\u0c4a\u0c02\u0c24 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c2b\u0c4b\u0c28\u0c4d \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c30\u0c4b \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f, \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c06 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f. \u0c05\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 journal \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c35\u0c3e\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c3e \u0c05\u0c28\u0c3f windows \u0c05\u0c21\u0c17\u0c35\u0c1a\u0c4d\u0c1a\u0c41, \u0c38\u0c4d\u0c1f\u0c3e\u0c02\u0c21\u0c30\u0c4d\u0c21\u0c4d \u0c16\u0c3e\u0c24\u0c3e\u0c32\u0c4b \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c3e\u0c32\u0c3f.\n\nk144 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk145 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f.\n\nk146 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c41\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c3f.\n\nk147 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f\n\nk148 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk149 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. windows \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f \u0c05\u0c21\u0c17\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c28\u0c3e, \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c02\u0c15\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c47, windows \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c07\u0c02\u0c24\u0c15\u0c41 \u0c2e\u0c41\u0c02\u0c26\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d journal \u0c28\u0c41 \u0c05\u0c21\u0c4d\u0c21\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c42 \u0c09\u0c02\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c41. \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d Windows Security \u0c32\u0c4b Firewall & network protection \u203a Allow an app through firewall \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk150 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk151 = \u0c05\u0c26\u0c47 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c28\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c35\u0c41.\n\nk152 = \u0c05\u0c26\u0c47 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c28\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c35\u0c41. windows \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f \u0c05\u0c21\u0c17\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c28\u0c3e, \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c02\u0c15\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c47, windows \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c07\u0c02\u0c24\u0c15\u0c41 \u0c2e\u0c41\u0c02\u0c26\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d journal \u0c28\u0c41 \u0c05\u0c21\u0c4d\u0c21\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c42 \u0c09\u0c02\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c41. \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d Windows Security \u0c32\u0c4b Firewall & network protection \u203a Allow an app through firewall \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk153 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32 \u0c35\u0c3f\u0c2d\u0c3e\u0c17\u0c02\u0c32\u0c4b \u0c06 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c2b\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c47, \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2f\u0c3e\u0c15\u0c4d\u0c38\u0c46\u0c38\u0c4d \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk154 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32 \u0c35\u0c3f\u0c2d\u0c3e\u0c17\u0c02\u0c32\u0c4b \u0c06 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c2b\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c47, \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2f\u0c3e\u0c15\u0c4d\u0c38\u0c46\u0c38\u0c4d \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. windows \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f \u0c05\u0c21\u0c17\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c28\u0c3e, \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c02\u0c15\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c47, windows \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c07\u0c02\u0c24\u0c15\u0c41 \u0c2e\u0c41\u0c02\u0c26\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d journal \u0c28\u0c41 \u0c05\u0c21\u0c4d\u0c21\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c42 \u0c09\u0c02\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c41. \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d Windows Security \u0c32\u0c4b Firewall & network protection \u203a Allow an app through firewall \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk155 = \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c42 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk156 = \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c42 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41 \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk157 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk158 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c47\u0c1c\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk159 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk160 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk161 = try opening the page again\n\nk162 = \u0c12\u0c15 \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c2a\u0c48 \u0c12\u0c15\u0c47\u0c38\u0c3e\u0c30\u0c3f \u0c12\u0c15 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f, \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c2e\u0c30\u0c4b \u0c16\u0c3e\u0c24\u0c3e \u0c24\u0c28\u0c26\u0c3f \u0c28\u0c21\u0c41\u0c2a\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f. \u0c06 \u0c16\u0c3e\u0c24\u0c3e \u0c24\u0c28 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c2a\u0c3e\u0c15, \u0c32\u0c47\u0c26\u0c3e \u0c32\u0c3e\u0c17\u0c4d \u0c06\u0c2b\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c3e\u0c15, \u0c2e\u0c40\u0c26\u0c3f \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c17\u0c32\u0c26\u0c41.\n\nk163 = \u0c08 \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c2a\u0c48 \u0c2e\u0c30\u0c4b \u0c16\u0c3e\u0c24\u0c3e \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk166 = \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f\n\nk167 = \"{ $label }\" \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c4d\u0c35\u0c17\u0c32\u0c26\u0c41\n\nk168 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c17\u0c32\u0c26\u0c41\n\nk169 = \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c07\u0c26\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c15\u0c28\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c02\u0c21\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c3e?\n\nk170 = \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c07\u0c26\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c15\u0c28\u0c3f\u0c2a\u0c3f\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f. \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c05\u0c15\u0c4d\u0c15\u0c21\u0c47 \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c02\u0c21\u0c3f. \u0c05\u0c26\u0c3f \u0c0e\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c1a\u0c48\u0c28\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c17\u0c32\u0c26\u0c41. \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c3e?\n\nk171 = solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c05\u0c21\u0c3f\u0c17\u0c3f\u0c24\u0c47, \u0c07\u0c26\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c15\u0c28\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c02\u0c21\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c3e?\n\nk172 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f, \u0c32\u0c47\u0c26\u0c3e \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c15\u0c3f\u0c02\u0c26 \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk173 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c2c\u0c21\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c4d\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c26\u0c41.\n\nk174 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk175 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c42\u0c38\u0c3f \u0c09\u0c02\u0c26\u0c3f, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c2e\u0c30\u0c4b \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c26\u0c3e\u0c28\u0c3f\u0c24\u0c4b \u0c07\u0c02\u0c15\u0c3e \u0c28\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f, \u0c32\u0c47\u0c26\u0c3e \u0c0e\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c21\u0c48\u0c28\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f. \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c26\u0c41.\n\nk176 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c15\u0c4b\u0c21\u0c4d\n\nk177 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk178 = \u0c08 \u0c15\u0c4b\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c4d\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c32\u0c47\u0c26\u0c3e \u0c1a\u0c47\u0c30\u0c4d\u0c1a\u0c3e\u0c32\u0c28\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk179 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c46\u0c30\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk180 = \u0c08 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47. \u0c05\u0c26\u0c3f \u0c15\u0c3e\u0c2a\u0c40 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f, \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2a\u0c47\u0c38\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk181 = \u0c08 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47. \u0c26\u0c40\u0c28\u0c4d\u0c28\u0c3f \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2a\u0c47\u0c38\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk182 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\n\nk183 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41\n\nk184 = \u0c39\u0c4b\u0c2e\u0c4d\n\nk185 = \u0c38\u0c4d\u0c25\u0c3e\u0c28\u0c02\n\nk186 = \u0c30\u0c28\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\n\nk187 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c2a\u0c4d\n\nk188 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41\n\nk189 = \u0c2a\u0c40\u0c30\u0c4d \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c41\n\nk190 = journal \u0c15\u0c4d\u0c35\u0c3f\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk191 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk192 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f \u2192\n\nk193 = \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk194 = { $name } \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c15\u0c4d\u0c38\u0c46\u0c38\u0c4d \u0c15\u0c4b\u0c32\u0c4d\u0c2a\u0c4b\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk195 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk196 = { $name } \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c3e\u0c32\u0c3e?\n\nk197 = \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk198 = \u0c30\u0c28\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u2192\n\nk199 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\n\nk200 = \u0c08 PC \u0c32\u0c4b \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c38\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c2e\u0c48\u0c15\u0c4d\u0c30\u0c4b\u0c2b\u0c4b\u0c28\u0c4d, \u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c40\u0c28\u0c4d \u0c2e\u0c30\u0c3f\u0c2f\u0c41 \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d \u0c27\u0c4d\u0c35\u0c28\u0c3f \u0c06\u0c2b\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c3e\u0c2f\u0c3f.\n\nk201 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk202 = \u0c07\u0c26\u0c3f \u0c0f\u0c2e\u0c3f \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f\n\nk203 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\n\nk204 = \u0c08 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c15\u0c41 \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f \u0c2e\u0c30\u0c4b \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c24\u0c4b \u0c09\u0c2e\u0c4d\u0c2e\u0c21\u0c3f \u0c2d\u0c3e\u0c17\u0c02 \u0c09\u0c02\u0c26\u0c3f. \u0c35\u0c47\u0c30\u0c47 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c02\u0c21\u0c3f.\n\nk205 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c09\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c05\u0c02\u0c24\u0c3e \u0c08 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c32\u0c4b, \u0c08 PC \u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk206 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f\n\nk207 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c35\u0c46\u0c28\u0c15\u0c4d\u0c15\u0c3f \u0c35\u0c46\u0c33\u0c4d\u0c33\u0c02\u0c21\u0c3f\n\nk208 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk209 = \u0c08 PC \u0c32\u0c4b \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f, \u0c26\u0c3e\u0c28\u0c3f\u0c32\u0c4b\u0c15\u0c3f \u0c35\u0c46\u0c33\u0c4d\u0c33\u0c47\u0c26\u0c3f \u0c05\u0c02\u0c24\u0c3e \u0c09\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk210 = \u0c2e\u0c4b\u0c21\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c2a\u0c02\u0c2a\u0c47 \u0c05\u0c2d\u0c4d\u0c2f\u0c30\u0c4d\u0c25\u0c28\u0c32\u0c41 \u0c08 PC \u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c3e\u0c2f\u0c3f. \"\u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\" \u0c28\u0c4a\u0c15\u0c4d\u0c15\u0c3f\u0c24\u0c47 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c2e\u0c4a\u0c26\u0c32\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk211 = \u0c2e\u0c40 \u0c2a\u0c47\u0c30\u0c41\u0c28\u0c41 \u0c38\u0c3e\u0c27\u0c3e\u0c30\u0c23 \u0c35\u0c1a\u0c28\u0c02\u0c17\u0c3e \u0c28\u0c2e\u0c4b\u0c26\u0c41 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk212 = \u0c2b\u0c48\u0c32\u0c4d \u0c2a\u0c3e\u0c24\u0c4d \u0c15\u0c3e\u0c26\u0c41, \u0c12\u0c15 \u0c2a\u0c47\u0c30\u0c41\u0c28\u0c41 \u0c28\u0c2e\u0c4b\u0c26\u0c41 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk213 = \u0c38\u0c3e\u0c27\u0c3e\u0c30\u0c23 \u0c32\u0c47\u0c2c\u0c41\u0c32\u0c4d \u0c15\u0c3e\u0c26\u0c41, \u0c2e\u0c3f\u0c2e\u0c4d\u0c2e\u0c32\u0c4d\u0c28\u0c3f \u0c2a\u0c3f\u0c32\u0c3f\u0c1a\u0c47 \u0c2a\u0c47\u0c30\u0c41\u0c28\u0c41 \u0c28\u0c2e\u0c4b\u0c26\u0c41 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f. \u0c07\u0c24\u0c30\u0c41\u0c32 \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c2e\u0c3f\u0c2e\u0c4d\u0c2e\u0c32\u0c4d\u0c28\u0c3f \u0c35\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c17\u0c41\u0c30\u0c4d\u0c24\u0c3f\u0c02\u0c1a\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c35\u0c3e\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk214 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c35\u0c3e\u0c21\u0c3e\u0c32\u0c4d\u0c38\u0c3f\u0c28 \u0c2a\u0c47\u0c30\u0c41\u0c28\u0c41 \u0c28\u0c2e\u0c4b\u0c26\u0c41 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk215 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c40\u0c28\u0c4d\u0c28\u0c3f \u0c38\u0c3e\u0c30\u0c3e\u0c02\u0c36\u0c3e\u0c32\u0c41, \u0c1f\u0c4d\u0c30\u0c3e\u0c28\u0c4d\u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c3f\u0c2a\u0c4d\u0c1f\u0c4d\u200c\u0c32\u0c32\u0c4b, \u0c0f \u0c17\u0c4a\u0c02\u0c24\u0c41 \u0c2e\u0c40\u0c26\u0c4b \u0c17\u0c41\u0c30\u0c4d\u0c24\u0c3f\u0c02\u0c1a\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c35\u0c3e\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c32\u0c32\u0c4b \u0c26\u0c40\u0c28\u0c4d\u0c28\u0c3f \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c48\u0c28\u0c3e \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk216 = \u0c2e\u0c40 \u0c2a\u0c47\u0c30\u0c41\n\nk217 = \u0c2e\u0c4a\u0c26\u0c1f\u0c3f \u0c2a\u0c47\u0c30\u0c41, \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c3f\u0c2e\u0c4d\u0c2e\u0c32\u0c4d\u0c28\u0c3f \u0c2a\u0c3f\u0c32\u0c3f\u0c1a\u0c47 \u0c2a\u0c47\u0c30\u0c41\n\nk218 = \u0c08 PC \u0c32\u0c4b\n\nk219 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk220 = \u0c08 PC \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c06\u0c1f\u0c4b\u0c2e\u0c47\u0c1f\u0c3f\u0c15\u0c4d\u200c\u0c17\u0c3e \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk221 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk222 = \u0c26\u0c36 { $n } / 8\n\nk223 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c15\u0c2e\u0c41\u0c02\u0c26\u0c47 \u0c06\u0c17\u0c3f\u0c02\u0c26\u0c3f.\n\nk224 = \u0c26\u0c40\u0c28\u0c3f\u0c15\u0c3f \u0c12\u0c15 \u0c28\u0c3f\u0c2e\u0c3f\u0c37\u0c02 \u0c2a\u0c1f\u0c4d\u0c1f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk225 = \u0c2e\u0c40\u0c30\u0c41 \u0c0f\u0c26\u0c3f \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c07\u0c26\u0c3f \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c1c\u0c30\u0c41\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47 \u0c28\u0c3f\u0c30\u0c4d\u0c23\u0c2f\u0c3f\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk226 = \u0c06\u0c32\u0c4b\u0c1a\u0c28\n\nk227 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c3e\u0c28\u0c41 \u0c09\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c05\u0c30\u0c4d\u0c25\u0c02 \u0c1a\u0c47\u0c38\u0c41\u0c15\u0c4b\u0c35\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c07\u0c26\u0c3f \u0c38\u0c39\u0c3e\u0c2f\u0c2a\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c1c\u0c30\u0c17\u0c3e\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c3e \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk228 = \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c1c\u0c30\u0c41\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f?\n\nk229 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk230 = File Explorer \u0c32\u0c4b \u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f\n\nk231 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } \u0c2c\u0c48\u0c1f\u0c4d\n   *[other] { NUMBER($quantity, useGrouping: 0) } \u0c2c\u0c48\u0c1f\u0c4d\u200c\u0c32\u0c41\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk238 = \u0c2e\u0c40\u0c30\u0c41 \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d \u0c05\u0c2f\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk239 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c2a\u0c4d\n\nk240 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u0c1a\u0c26\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk241 = \u0c2e\u0c4b\u0c21\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk242 = \u0c08 PC\u200c\u0c28\u0c41 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk243 = \u0c2e\u0c4b\u0c21\u0c32\u0c4d\u200c\u0c32\u0c41 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c3f\n\nk244 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c3f\u0c26\u0c4d\u0c27\u0c02 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk245 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk246 = \u0c06\u0c2a\u0c02\u0c21\u0c3f\n\nk247 = journal\n\nk248 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk249 = \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41\n\nk250 = \u0c2a\u0c47\u0c30\u0c41 \u0c32\u0c47\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\n\nk251 = \u0c06 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c2a\u0c28\u0c3f\u0c28\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk252 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c15\u0c4b\u0c38\u0c02 \u0c38\u0c4d\u0c35\u0c2f\u0c02\u0c1a\u0c3e\u0c32\u0c15\u0c02\u0c17\u0c3e \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk253 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c28\u0c41 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk254 = \u0c38\u0c4d\u0c35\u0c2f\u0c02\u0c1a\u0c3e\u0c32\u0c15 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41\n\nk255 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c38\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk256 = \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $target } \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c09\u0c02\u0c26\u0c3f\n\nk257 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk258 = \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk259 = \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk260 = \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c15\u0c4a\u0c24\u0c4d\u0c24\u0c26\u0c3f \u0c15\u0c4b\u0c38\u0c02 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk261 = \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c30\u0c4b\u0c1c\u0c41\n\nk262 = \u0c07\u0c26\u0c3f \u0c21\u0c47\u0c1f\u0c3e \u0c35\u0c3f\u0c28\u0c3f\u0c2f\u0c4b\u0c17\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c32\u0c46\u0c15\u0c4d\u0c15\u0c3f\u0c02\u0c1a\u0c47 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d. \u0c05\u0c02\u0c26\u0c41\u0c15\u0c47 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk263 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c26\u0c41, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c05\u0c26\u0c3f \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk264 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c30\u0c4b\u0c2e\u0c3f\u0c02\u0c17\u0c4d, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk265 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41. \u0c05\u0c02\u0c26\u0c41\u0c15\u0c47 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk266 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk267 = \u0c15\u0c4a\u0c24\u0c4d\u0c24\u0c26\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c2f\u0c4d\u0c2f\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk268 = { $target } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk269 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c24\u0c28\u0c3f\u0c16\u0c40\u0c28\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f.\n\nk270 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c24\u0c28\u0c3f\u0c16\u0c40\u0c28\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c38\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c47 \u0c09\u0c02\u0c26\u0c3f.\n\nk271 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c35\u0c3f\u0c2b\u0c32\u0c2e\u0c48\u0c02\u0c26\u0c3f\n\nk272 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41.\n\nk273 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c07\u0c02\u0c15\u0c3e \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk274 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c3f\u0c2b\u0c32\u0c2e\u0c48\u0c02\u0c26\u0c3f\n\nk275 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c26\u0c3f. \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24\u0c3f \u0c38\u0c3e\u0c30\u0c3f \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk276 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c15 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41. \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c15\u0c4b\u0c38\u0c02 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk277 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk278 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c26\u0c3f.\n\nk279 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk280 = journal { $version }\n\nk281 = \u0c0e\u0c02\u0c24 \u0c24\u0c30\u0c1a\u0c41\u0c17\u0c3e\n\nk282 = \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk283 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c28\u0c41 \u0c05\u0c2e\u0c32\u0c41 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f.\n\nk284 = { $downloaded } \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk285 = \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c47\n\nk286 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f\u0c38\u0c3e\u0c30\u0c3f \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c38\u0c3f\u0c02\u0c26\u0c3f { $relative }\n\nk287 = \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c28\u0c46\u0c32\n\nk288 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c15\u0c4b\u0c38\u0c02 \u0c07\u0c2a\u0c4d\u0c2a\u0c1f\u0c3f\u0c35\u0c30\u0c15\u0c41 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c41\n\nk289 = \u0c2e\u0c40 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c32\u0c28\u0c41 \u0c38\u0c47\u0c35\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c40 \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c32 \u0c2b\u0c48\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c38\u0c3f \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk290 = \u0c35\u0c3f\u0c28\u0c3f\u0c2f\u0c4b\u0c17 \u0c21\u0c47\u0c1f\u0c3e \u0c0f\u0c26\u0c40 \u0c2a\u0c02\u0c2a\u0c2c\u0c21\u0c26\u0c41. \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c24\u0c46\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c2a\u0c30\u0c3f\u0c2e\u0c3f\u0c24\u0c41\u0c32\u0c41 \u0c32\u0c47\u0c28\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1c\u0c30\u0c41\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk291 = \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24\u0c3f \u0c38\u0c3e\u0c30\u0c3f \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk292 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk293 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk294 = \u0c08 \u0c2c\u0c3f\u0c32\u0c4d\u0c21\u0c4d\u200c\u0c15\u0c41 \u0c24\u0c28\u0c02\u0c24\u0c1f \u0c24\u0c3e\u0c28\u0c47 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c09\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c24\u0c28\u0c3f\u0c16\u0c40 \u0c1a\u0c47\u0c2f\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c26\u0c41.\n\nk295 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c35\u0c41\n\nk296 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c3e\u0c1c\u0c3e\u0c17\u0c3e \u0c09\u0c02\u0c26\u0c3f\n\nk297 = \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c35\u0c3e\u0c30\u0c02\n\nk298 = \u0c0f\u0c2e\u0c3f \u0c1c\u0c30\u0c3f\u0c17\u0c3f\u0c02\u0c26\u0c3f\n\nk299 = \u0c2e\u0c40 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41\n\n",
"th": "k0 = \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk1 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e17\u0e2d\u0e23\u0e4c\u0e21\u0e34\u0e19\u0e31\u0e25\n\nk2 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e22\u0e49\u0e32\u0e22\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e2d\u0e22\u0e39\u0e48\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\u0e15\u0e31\u0e49\u0e07\u0e41\u0e15\u0e48\u0e41\u0e23\u0e01\n\nk3 = \u0e01\u0e32\u0e23\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e0a\u0e48\u0e27\u0e22\u0e1b\u0e01\u0e1b\u0e49\u0e2d\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e14\u0e49\u0e08\u0e32\u0e01 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk4 = \u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk5 = solstone\n\nk6 = \u0e40\u0e1a\u0e23\u0e32\u0e27\u0e4c\u0e40\u0e0b\u0e2d\u0e23\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e40\u0e1b\u0e34\u0e14\n\nk7 = \u0e2b\u0e19\u0e49\u0e32\u0e15\u0e48\u0e32\u0e07\u0e19\u0e35\u0e49\u0e08\u0e30\u0e44\u0e1b\u0e15\u0e48\u0e2d\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk8 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e43\u0e19\u0e40\u0e1a\u0e23\u0e32\u0e27\u0e4c\u0e40\u0e0b\u0e2d\u0e23\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk9 = \u0e22\u0e01\u0e40\u0e25\u0e34\u0e01\n\nk10 = \u0e40\u0e25\u0e37\u0e2d\u0e01\n\nk11 = \u0e1b\u0e34\u0e14\n\nk12 = \u0e19\u0e35\u0e48\u0e04\u0e37\u0e2d journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk13 = \u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e15\u0e48\u0e2d\n\nk14 = \u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e15\u0e48\u0e2d\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone\n\nk15 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e41\u0e25\u0e49\u0e27 \u2713\n\nk16 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e41\u0e25\u0e49\u0e27\n\nk17 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\n\nk18 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e40\u0e25\u0e37\u0e2d\u0e01\u0e02\u0e49\u0e2d\u0e04\u0e27\u0e32\u0e21\u0e41\u0e25\u0e49\u0e27\u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\n\nk19 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk20 = \u0e08\u0e30\u0e2b\u0e21\u0e14\u0e2d\u0e32\u0e22\u0e38\u0e43\u0e19 { $time }\n\nk21 = \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk22 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e21\u0e35\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk23 = \u0e42\u0e2b\u0e25\u0e14\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk24 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e42\u0e2b\u0e25\u0e14\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u2026\n\nk25 = \u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk26 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk27 = journal \u0e2d\u0e37\u0e48\u0e19\n\nk28 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk29 = \u0e1e\u0e37\u0e49\u0e19\u0e17\u0e35\u0e48\u0e14\u0e34\u0e2a\u0e01\u0e4c\u0e17\u0e35\u0e48\u0e43\u0e0a\u0e49\n\nk30 = \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk31 = \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk32 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk33 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e23\u0e34\u0e48\u0e21\u2026\n\nk34 = \u0e2b\u0e22\u0e38\u0e14\u0e41\u0e25\u0e49\u0e27\n\nk35 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e2b\u0e22\u0e38\u0e14\u2026\n\nk36 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e41\u0e2d\u0e1b solstone \u0e2a\u0e33\u0e2b\u0e23\u0e31\u0e1a windows\n\nk37 = { $done } \u0e08\u0e32\u0e01 { $total }\n\nk38 = task_installed \u0e15\u0e49\u0e2d\u0e07\u0e40\u0e1b\u0e47\u0e19\u0e04\u0e48\u0e32\u0e1a\u0e39\u0e25\u0e35\u0e19\n\nk39 = journal \u0e44\u0e21\u0e48\u0e23\u0e30\u0e1a\u0e38\u0e2a\u0e32\u0e40\u0e2b\u0e15\u0e38\n\nk40 = \u0e40\u0e23\u0e35\u0e22\u0e01\u0e43\u0e0a\u0e49 { \"solstone journal\" } \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49: { $error }\n\nk41 = \u0e23\u0e31\u0e19\u0e04\u0e33\u0e2a\u0e31\u0e48\u0e07 journal \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk42 = \u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e15\u0e23\u0e07\u0e01\u0e31\u0e1a\u0e17\u0e35\u0e48\u0e41\u0e2a\u0e14\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk43 = \u0e44\u0e21\u0e48\u0e23\u0e39\u0e49\u0e08\u0e31\u0e01\u0e08\u0e38\u0e14\u0e1b\u0e23\u0e30\u0e2a\u0e07\u0e04\u0e4c\u0e02\u0e2d\u0e07\u0e25\u0e33\u0e14\u0e31\u0e1a\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19 { $intent }\n\nk44 = \u0e44\u0e21\u0e48\u0e1e\u0e1a\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e31\u0e49\u0e19\n\nk45 = \u0e40\u0e1b\u0e34\u0e14\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk46 = \u0e40\u0e25\u0e37\u0e2d\u0e01\u0e17\u0e35\u0e48\u0e40\u0e01\u0e47\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk47 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e41\u0e25\u0e49\u0e27 \u0e40\u0e1b\u0e34\u0e14\u0e41\u0e2d\u0e1b\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e17\u0e33\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk48 = \u0e02\u0e49\u0e32\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e2d\u0e1b\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01\u0e41\u0e2d\u0e1b journal \u0e41\u0e25\u0e49\u0e27\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk49 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e15\u0e48\u0e2d\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk50 = \u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19\u0e23\u0e39\u0e1b\u0e41\u0e1a\u0e1a\u0e44\u0e1a\u0e15\u0e4c\n\nk51 = \u0e21\u0e35\u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e21\u0e32\u0e01\u0e40\u0e01\u0e34\u0e19\u0e44\u0e1b\n\nk52 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\n\nk53 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\n\nk54 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e02\u0e19\u0e32\u0e14\u0e44\u0e2d\u0e04\u0e2d\u0e19\n\nk55 = \u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e02\u0e19\u0e32\u0e14 { $side } px \u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48 PNG \u0e02\u0e19\u0e32\u0e14 { $side } px\n\nk56 = \u0e02\u0e19\u0e32\u0e14\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e1c\u0e34\u0e14\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14: { $side }\n\nk57 = \u0e19\u0e31\u0e48\u0e19\u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e17\u0e35\u0e48\u0e2d\u0e22\u0e39\u0e48\u0e02\u0e2d\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk58 = journal \u0e44\u0e21\u0e48\u0e15\u0e2d\u0e1a\u0e2a\u0e19\u0e2d\u0e07\n\nk59 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e15\u0e2d\u0e1a\u0e01\u0e25\u0e31\u0e1a\u0e14\u0e49\u0e27\u0e22\u0e2a\u0e16\u0e32\u0e19\u0e30 { $status }\n\nk60 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e15\u0e2d\u0e1a\u0e01\u0e25\u0e31\u0e1a\u0e44\u0e21\u0e48\u0e15\u0e23\u0e07\u0e15\u0e32\u0e21\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14\u0e44\u0e27\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk61 = \u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e15\u0e23\u0e07\u0e01\u0e31\u0e1a\u0e17\u0e35\u0e48\u0e41\u0e2a\u0e14\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk62 = \u0e21\u0e35\u0e01\u0e32\u0e23\u0e17\u0e33\u0e07\u0e32\u0e19\u0e2d\u0e37\u0e48\u0e19\u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e2d\u0e22\u0e39\u0e48 \u0e23\u0e2d\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e01\u0e48\u0e2d\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk63 = \u0e41\u0e2d\u0e1b\u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk64 = \u0e19\u0e31\u0e48\u0e19\u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk65 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e1e\u0e32\u0e23\u0e32\u0e21\u0e34\u0e40\u0e15\u0e2d\u0e23\u0e4c on\n\nk66 = \u0e1a\u0e31\u0e19\u0e17\u0e36\u0e01\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e1f\u0e25\u0e4c\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e02\u0e2d\u0e07\u0e41\u0e2d\u0e1b\u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk67 = \u0e1b\u0e25\u0e32\u0e22\u0e17\u0e32\u0e07\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e40\u0e2a\u0e49\u0e19\u0e17\u0e32\u0e07\u0e1c\u0e34\u0e14\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14\n\nk68 = \u0e44\u0e21\u0e48\u0e23\u0e39\u0e49\u0e08\u0e31\u0e01\u0e04\u0e33\u0e02\u0e2d { $command }\n\nk69 = { $method } { $path } \u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e40\u0e2a\u0e49\u0e19\u0e17\u0e32\u0e07\u0e02\u0e2d\u0e07 journal \u0e17\u0e35\u0e48\u0e41\u0e2d\u0e1b\u0e43\u0e0a\u0e49\n\nk70 = \u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e21\u0e35 Microsoft Edge WebView2 Runtime \u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07 WebView2 Runtime \u0e08\u0e32\u0e01 Microsoft \u0e41\u0e25\u0e49\u0e27\u0e40\u0e1b\u0e34\u0e14 journal \u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk71 = \u0e1a\u0e34\u0e25\u0e14\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e04\u0e33\u0e2a\u0e31\u0e48\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e1a\u0e1a\u0e40\u0e19\u0e17\u0e35\u0e1f\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk72 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e01\u0e48\u0e2d\u0e19\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19 journal\n\nk73 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e2d\u0e1b\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e08\u0e36\u0e07\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19 journal \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e1b\u0e34\u0e14\u0e41\u0e25\u0e49\u0e27\u0e40\u0e1b\u0e34\u0e14\u0e41\u0e2d\u0e1b journal \u0e43\u0e2b\u0e21\u0e48\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07 \u0e2b\u0e32\u0e01\u0e22\u0e31\u0e07\u0e25\u0e47\u0e2d\u0e01\u0e2d\u0e22\u0e39\u0e48 \u0e43\u0e2b\u0e49\u0e15\u0e34\u0e14\u0e15\u0e48\u0e2d\u0e1d\u0e48\u0e32\u0e22\u0e0a\u0e48\u0e27\u0e22\u0e40\u0e2b\u0e25\u0e37\u0e2d\n\nk74 = JSON \u0e02\u0e49\u0e2d\u0e04\u0e27\u0e32\u0e21\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e16\u0e39\u0e01\u0e15\u0e49\u0e2d\u0e07: { $error }\n\nk75 = \u0e1a\u0e34\u0e25\u0e14\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e04\u0e23\u0e31\u0e49\u0e07\u0e41\u0e23\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk76 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49: { $error }\n\nk77 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e04\u0e23\u0e31\u0e49\u0e07\u0e41\u0e23\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk78 = \u0e2d\u0e48\u0e32\u0e19\u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e02\u0e2d\u0e07 journal \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk79 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk80 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08: { $error }\n\nk81 = windows \u0e40\u0e1b\u0e34\u0e14 { $target } \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk82 = \u0e40\u0e1b\u0e34\u0e14\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk83 = \u0e40\u0e1b\u0e34\u0e14\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 (\u0e02\u0e49\u0e2d\u0e1c\u0e34\u0e14\u0e1e\u0e25\u0e32\u0e14 windows { $opened })\n\nk84 = \u0e40\u0e1b\u0e34\u0e14\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e40\u0e23\u0e34\u0e48\u0e21\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk85 = \u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 (\u0e02\u0e49\u0e2d\u0e1c\u0e34\u0e14\u0e1e\u0e25\u0e32\u0e14 windows { $result })\n\nk86 = \u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e40\u0e23\u0e34\u0e48\u0e21\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk87 = journal \u0e44\u0e21\u0e48\u0e23\u0e32\u0e22\u0e07\u0e32\u0e19\u0e2a\u0e16\u0e32\u0e19\u0e30\n\nk88 = \u0e2a\u0e04\u0e35\u0e21\u0e32\u0e2a\u0e16\u0e32\u0e19\u0e30\u0e1c\u0e34\u0e14\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14: { $schema }\n\nk89 = \u0e1a\u0e31\u0e19\u0e17\u0e36\u0e01\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk90 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e17\u0e2d\u0e23\u0e4c\u0e21\u0e34\u0e19\u0e31\u0e25\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49: { $error }\n\nk91 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e17\u0e2d\u0e23\u0e4c\u0e21\u0e34\u0e19\u0e31\u0e25\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk92 = \u0e44\u0e21\u0e48\u0e23\u0e39\u0e49\u0e08\u0e31\u0e01\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\n\nk93 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk94 = \u0e41\u0e2d\u0e1b journal \u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e15\u0e48\u0e32\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49{ \"\\u000a\" }{ $reason }\n\nk95 = \u0e41\u0e2d\u0e1b journal \u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e15\u0e48\u0e32\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e23\u0e35\u0e2a\u0e15\u0e32\u0e23\u0e4c\u0e15\u0e41\u0e2d\u0e1b journal \u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk96 = \u0e2a\u0e16\u0e32\u0e19\u0e30\n\nk97 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk98 = \u0e41\u0e2d\u0e1b\u0e19\u0e35\u0e49\u0e0a\u0e48\u0e27\u0e22\u0e43\u0e2b\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e17\u0e33\u0e07\u0e32\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e23\u0e32\u0e27\u0e4c\u0e40\u0e0b\u0e2d\u0e23\u0e4c\n\nk99 = \u0e20\u0e32\u0e1e\u0e23\u0e27\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk100 = \u0e1e\u0e1a journal \u0e41\u0e25\u0e49\u0e27\n\nk101 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d { $relative }\n\nk102 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48\n\nk103 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48 \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk104 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d { $relative } \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk105 = \u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\u0e40\u0e27\u0e25\u0e32\u0e17\u0e35\u0e48\u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\n\nk106 = \u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\u0e40\u0e27\u0e25\u0e32\u0e17\u0e35\u0e48\u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14 \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk107 = \u0e40\u0e1b\u0e34\u0e14\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk108 = \u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2b\u0e21\u0e14\u0e2d\u0e32\u0e22\u0e38\u0e41\u0e25\u0e49\u0e27\n\nk109 = \u0e15\u0e33\u0e41\u0e2b\u0e19\u0e48\u0e07\u0e17\u0e35\u0e48\u0e08\u0e31\u0e14\u0e40\u0e01\u0e47\u0e1a\n\nk110 = \u0e2b\u0e32\u0e01\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19 journal \u0e43\u0e2b\u0e49\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e2b\u0e23\u0e37\u0e2d\u0e02\u0e49\u0e32\u0e21\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e19\u0e31\u0e49\u0e19 \u0e04\u0e38\u0e13\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e41\u0e2d\u0e1b\u0e20\u0e32\u0e22\u0e2b\u0e25\u0e31\u0e07\u0e44\u0e14\u0e49\u0e43\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk111 = \u0e02\u0e49\u0e32\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e2d\u0e1b\n\nk112 = \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e25\u0e07\n\nk113 = \u0e2b\u0e32\u0e01\u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e2d\u0e07 journal \u0e19\u0e35\u0e49\u0e43\u0e19\u0e17\u0e35\u0e48\u0e19\u0e31\u0e49\u0e19 journal \u0e43\u0e2b\u0e21\u0e48\u0e08\u0e30\u0e23\u0e31\u0e1a\u0e0a\u0e48\u0e27\u0e07\u0e15\u0e48\u0e2d \u0e41\u0e25\u0e30 journal \u0e19\u0e35\u0e49\u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e0a\u0e49\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk114 = journal \u0e2d\u0e37\u0e48\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk115 = \u0e17\u0e31\u0e49\u0e07\u0e2a\u0e2d\u0e07\u0e21\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e36\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e17\u0e35\u0e48\u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\u0e2d\u0e22\u0e39\u0e48\n\nk116 = journal \u0e43\u0e19 { $path } \u0e43\u0e0a\u0e49\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e17\u0e35\u0e48\u0e40\u0e02\u0e49\u0e32\u0e23\u0e2b\u0e31\u0e2a\u0e0a\u0e38\u0e14\u0e19\u0e35\u0e49\u0e23\u0e48\u0e27\u0e21\u0e01\u0e31\u0e19 \u0e0b\u0e36\u0e48\u0e07\u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e42\u0e14\u0e22 sol pbc \u0e43\u0e0a\u0e49\u0e44\u0e14\u0e49\u0e17\u0e35\u0e25\u0e30 journal \u0e40\u0e17\u0e48\u0e32\u0e19\u0e31\u0e49\u0e19 \u0e2b\u0e32\u0e01 journal \u0e19\u0e35\u0e49\u0e2b\u0e22\u0e38\u0e14\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25 \u0e43\u0e2b\u0e49\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e0a\u0e49\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\u0e43\u0e19\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk117 = \u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e43\u0e2b\u0e21\u0e48\n\nk118 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e19 { $path } \u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e17\u0e33\u0e07\u0e32\u0e19\u0e41\u0e25\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e17\u0e35\u0e48\u0e40\u0e14\u0e34\u0e21\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e41\u0e1b\u0e25\u0e07 \u0e08\u0e32\u0e01\u0e19\u0e31\u0e49\u0e19\u0e08\u0e30\u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32 \u0e0b\u0e36\u0e48\u0e07\u0e04\u0e38\u0e13\u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e08\u0e32\u0e01\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e44\u0e14\u0e49\n\nk119 = \u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e43\u0e2b\u0e21\u0e48\u0e44\u0e2b\u0e21?\n\nk120 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e17\u0e33\u0e07\u0e32\u0e19\u0e41\u0e25\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e40\u0e14\u0e34\u0e21\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e41\u0e1b\u0e25\u0e07 \u0e23\u0e30\u0e2b\u0e27\u0e48\u0e32\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e04\u0e38\u0e13\u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e08\u0e32\u0e01\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e44\u0e14\u0e49 \u0e41\u0e25\u0e30\u0e01\u0e25\u0e31\u0e1a\u0e21\u0e32\u0e43\u0e0a\u0e49 journal \u0e19\u0e35\u0e49\u0e44\u0e14\u0e49\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\n\nk121 = \u0e2a\u0e25\u0e31\u0e1a\n\nk122 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e19 { $path } \u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e17\u0e33\u0e07\u0e32\u0e19\u0e41\u0e25\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e17\u0e35\u0e48\u0e40\u0e14\u0e34\u0e21\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e41\u0e1b\u0e25\u0e07 \u0e04\u0e38\u0e13\u0e01\u0e25\u0e31\u0e1a\u0e21\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e14\u0e49\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\n\nk123 = \u0e2a\u0e25\u0e31\u0e1a\u0e44\u0e1b\u0e22\u0e31\u0e07 journal \u0e43\u0e19 { $path } \u0e44\u0e2b\u0e21?\n\nk124 = \u0e2a\u0e25\u0e31\u0e1a\u0e44\u0e1b\u0e22\u0e31\u0e07 journal \u0e19\u0e35\u0e49\n\nk125 = \u0e21\u0e32\u0e2a\u0e23\u0e49\u0e32\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk126 = \u0e25\u0e49\u0e32\u0e07 PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\n\nk127 = \u0e04\u0e27\u0e32\u0e21\u0e17\u0e23\u0e07\u0e08\u0e33\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e43\u0e0a\u0e49 PIN \u0e1a\u0e19\u0e17\u0e38\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk128 = \u0e25\u0e49\u0e32\u0e07 PIN\n\nk129 = \u0e25\u0e49\u0e32\u0e07 PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk130 = PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e1b\u0e34\u0e14\u0e2d\u0e22\u0e39\u0e48\n\nk131 = \u0e25\u0e49\u0e32\u0e07 PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e44\u0e2b\u0e21?\n\nk132 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = journal\u00b7\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk135 = \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e02\u0e2d\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk136 = \u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u00b7\u0e43\u0e0a\u0e49\u0e07\u0e32\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk137 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u2026\n\nk138 = \u0e0b\u0e48\u0e2d\u0e21\u0e41\u0e0b\u0e21\u0e2b\u0e23\u0e37\u0e2d\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e41\u0e2d\u0e1b journal \u0e43\u0e2b\u0e21\u0e48 \u0e41\u0e25\u0e49\u0e27\u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e2b\u0e21\u0e48\n\nk139 = \u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e44\u0e2b\u0e21? \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e17\u0e35\u0e48\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e1c\u0e48\u0e32\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e2d\u0e22\u0e39\u0e48\u0e08\u0e30\u0e16\u0e39\u0e01\u0e15\u0e31\u0e14\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\n\nk140 = \u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk141 = \u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e41\u0e25\u0e49\u0e27\n\nk142 = \u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\u0e44\u0e14\u0e49 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e2d\u0e37\u0e48\u0e19\u0e08\u0e30\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e2b\u0e32\u0e01\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e42\u0e17\u0e23\u0e28\u0e31\u0e1e\u0e17\u0e4c\u0e2b\u0e23\u0e37\u0e2d\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2d\u0e37\u0e48\u0e19\u0e1c\u0e48\u0e32\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e2d\u0e07 \u0e43\u0e2b\u0e49\u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e08\u0e32\u0e01\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\n\nk143 = \u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\u0e44\u0e14\u0e49 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e2d\u0e37\u0e48\u0e19\u0e08\u0e30\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e2b\u0e32\u0e01\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e42\u0e17\u0e23\u0e28\u0e31\u0e1e\u0e17\u0e4c\u0e2b\u0e23\u0e37\u0e2d\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2d\u0e37\u0e48\u0e19\u0e1c\u0e48\u0e32\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e2d\u0e07 \u0e43\u0e2b\u0e49\u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e08\u0e32\u0e01\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22 \u0e08\u0e32\u0e01\u0e19\u0e31\u0e49\u0e19 windows \u0e2d\u0e32\u0e08\u0e16\u0e32\u0e21\u0e27\u0e48\u0e32\u0e08\u0e30\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e43\u0e2b\u0e49 journal \u0e43\u0e0a\u0e49\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e44\u0e2b\u0e21 \u0e2b\u0e32\u0e01\u0e43\u0e0a\u0e49\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e21\u0e32\u0e15\u0e23\u0e10\u0e32\u0e19 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e15\u0e49\u0e2d\u0e07\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\n\nk144 = \u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk145 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e27\u0e48\u0e32 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e2d\u0e22\u0e39\u0e48\u0e2b\u0e23\u0e37\u0e2d\u0e44\u0e21\u0e48\n\nk146 = \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk147 = \u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\n\nk148 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e02\u0e13\u0e30\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e2d\u0e22\u0e39\u0e48\n\nk149 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e02\u0e13\u0e30\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e2b\u0e32\u0e01 windows \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e16\u0e32\u0e21\u0e41\u0e25\u0e30\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e48\u0e2d\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e35\u0e49\u0e43\u0e19 windows \u0e2d\u0e32\u0e08\u0e1a\u0e25\u0e47\u0e2d\u0e01 journal \u0e2d\u0e22\u0e39\u0e48 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e44\u0e14\u0e49\u0e43\u0e19 \"\u0e04\u0e27\u0e32\u0e21\u0e1b\u0e25\u0e2d\u0e14\u0e20\u0e31\u0e22\u0e02\u0e2d\u0e07 Windows\" \u0e17\u0e35\u0e48 \"\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c & \u0e01\u0e32\u0e23\u0e1b\u0e49\u0e2d\u0e07\u0e01\u0e31\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\" \u203a \"\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e41\u0e2d\u0e1b\u0e1c\u0e48\u0e32\u0e19\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c\"\n\nk150 = \u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\n\nk151 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e42\u0e14\u0e22\u0e15\u0e23\u0e07\n\nk152 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e42\u0e14\u0e22\u0e15\u0e23\u0e07 \u0e2b\u0e32\u0e01 windows \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e16\u0e32\u0e21\u0e41\u0e25\u0e30\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e48\u0e2d\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e35\u0e49\u0e43\u0e19 windows \u0e2d\u0e32\u0e08\u0e1a\u0e25\u0e47\u0e2d\u0e01 journal \u0e2d\u0e22\u0e39\u0e48 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e44\u0e14\u0e49\u0e43\u0e19 \"\u0e04\u0e27\u0e32\u0e21\u0e1b\u0e25\u0e2d\u0e14\u0e20\u0e31\u0e22\u0e02\u0e2d\u0e07 Windows\" \u0e17\u0e35\u0e48 \"\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c & \u0e01\u0e32\u0e23\u0e1b\u0e49\u0e2d\u0e07\u0e01\u0e31\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\" \u203a \"\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e41\u0e2d\u0e1b\u0e1c\u0e48\u0e32\u0e19\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c\"\n\nk153 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e15\u0e23\u0e32\u0e1a\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e30\u0e1b\u0e34\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e1b\u0e34\u0e14\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e19\u0e35\u0e49\u0e43\u0e19\u0e2b\u0e19\u0e49\u0e32 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\" \u0e02\u0e2d\u0e07 journal\n\nk154 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e15\u0e23\u0e32\u0e1a\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e30\u0e1b\u0e34\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e1b\u0e34\u0e14\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e19\u0e35\u0e49\u0e43\u0e19\u0e2b\u0e19\u0e49\u0e32 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\" \u0e02\u0e2d\u0e07 journal \u0e2b\u0e32\u0e01 windows \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e16\u0e32\u0e21\u0e41\u0e25\u0e30\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e48\u0e2d\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e35\u0e49\u0e43\u0e19 windows \u0e2d\u0e32\u0e08\u0e1a\u0e25\u0e47\u0e2d\u0e01 journal \u0e2d\u0e22\u0e39\u0e48 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e44\u0e14\u0e49\u0e43\u0e19 \"\u0e04\u0e27\u0e32\u0e21\u0e1b\u0e25\u0e2d\u0e14\u0e20\u0e31\u0e22\u0e02\u0e2d\u0e07 Windows\" \u0e17\u0e35\u0e48 \"\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c & \u0e01\u0e32\u0e23\u0e1b\u0e49\u0e2d\u0e07\u0e01\u0e31\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\" \u203a \"\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e41\u0e2d\u0e1b\u0e1c\u0e48\u0e32\u0e19\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c\"\n\nk155 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e04\u0e22\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\n\nk156 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e04\u0e22\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk157 = \u0e40\u0e1b\u0e34\u0e14\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk158 = \u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk159 = \u0e40\u0e1b\u0e34\u0e14\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e2b\u0e21\u0e48\n\nk160 = \u0e40\u0e1b\u0e34\u0e14 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk161 = try opening the page again\n\nk162 = \u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e2b\u0e19\u0e36\u0e48\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e40\u0e23\u0e35\u0e22\u0e01\u0e43\u0e0a\u0e49 journal \u0e44\u0e14\u0e49\u0e17\u0e35\u0e25\u0e30\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23 \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e2d\u0e37\u0e48\u0e19\u0e01\u0e33\u0e25\u0e31\u0e07\u0e43\u0e0a\u0e49 journal \u0e02\u0e2d\u0e07\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e19\u0e31\u0e49\u0e19 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e23\u0e34\u0e48\u0e21\u0e44\u0e14\u0e49\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e19\u0e31\u0e49\u0e19\u0e2b\u0e22\u0e38\u0e14 journal \u0e2b\u0e23\u0e37\u0e2d\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e2d\u0e2d\u0e01\n\nk163 = journal \u0e02\u0e2d\u0e07\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e2d\u0e37\u0e48\u0e19\u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\u0e1a\u0e19\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk166 = \u0e40\u0e2a\u0e23\u0e47\u0e08\u0e2a\u0e34\u0e49\u0e19\n\nk167 = \"{ $label }\" \u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e41\u0e25\u0e49\u0e27\n\nk168 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e41\u0e25\u0e49\u0e27\n\nk169 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e15\u0e2d\u0e1a\u0e1a\u0e19\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19 \u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e0a\u0e48\u0e44\u0e2b\u0e21?\n\nk170 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e15\u0e2d\u0e1a\u0e1a\u0e19\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e08\u0e32\u0e01\u0e17\u0e38\u0e01\u0e17\u0e35\u0e48 \u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e0a\u0e48\u0e44\u0e2b\u0e21?\n\nk171 = \u0e2b\u0e32\u0e01\u0e41\u0e2d\u0e1b solstone \u0e16\u0e32\u0e21 \u0e43\u0e2b\u0e49\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e15\u0e2d\u0e1a\u0e43\u0e19\u0e41\u0e2d\u0e1b \u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e0a\u0e48\u0e44\u0e2b\u0e21?\n\nk172 = \u0e40\u0e25\u0e34\u0e01\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07 \u0e2b\u0e23\u0e37\u0e2d\u0e19\u0e33\u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01 \"\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\"\n\nk173 = \u0e40\u0e25\u0e34\u0e01\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e41\u0e25\u0e49\u0e27 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e08\u0e30\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e08\u0e30\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk174 = \u0e40\u0e25\u0e34\u0e01\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\n\nk175 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2d\u0e22\u0e39\u0e48 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e2d\u0e37\u0e48\u0e19\u0e08\u0e36\u0e07\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e42\u0e14\u0e22\u0e15\u0e23\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22 \u0e2b\u0e23\u0e37\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e43\u0e14\u0e01\u0e47\u0e44\u0e14\u0e49 \u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\n\nk176 = \u0e23\u0e2b\u0e31\u0e2a\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk177 = \u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk178 = \u0e2a\u0e41\u0e01\u0e19\u0e23\u0e2b\u0e31\u0e2a\u0e19\u0e35\u0e49\u0e2b\u0e23\u0e37\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e1a\u0e19\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e17\u0e35\u0e48\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e40\u0e1e\u0e34\u0e48\u0e21\n\nk179 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u2026\n\nk180 = \u0e25\u0e34\u0e07\u0e01\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e09\u0e1e\u0e32\u0e30\u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e41\u0e25\u0e49\u0e27 \u0e43\u0e2b\u0e49\u0e27\u0e32\u0e07\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk181 = \u0e25\u0e34\u0e07\u0e01\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e09\u0e1e\u0e32\u0e30\u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e41\u0e25\u0e49\u0e27\u0e27\u0e32\u0e07\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk182 = \u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk183 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk184 = \u0e2b\u0e19\u0e49\u0e32\u0e2b\u0e25\u0e31\u0e01\n\nk185 = \u0e15\u0e33\u0e41\u0e2b\u0e19\u0e48\u0e07\u0e17\u0e35\u0e48\u0e08\u0e31\u0e14\u0e40\u0e01\u0e47\u0e1a\n\nk186 = \u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk187 = \u0e01\u0e32\u0e23\u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk188 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\n\nk189 = journal \u0e17\u0e35\u0e48\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e01\u0e31\u0e19\n\nk190 = \u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01 journal\n\nk191 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e2b\u0e22\u0e38\u0e14 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u2026\n\nk192 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e43\u0e19 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u2192\n\nk193 = \u0e19\u0e33\u0e2d\u0e2d\u0e01\n\nk194 = { $name } \u0e08\u0e30\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e04\u0e38\u0e13\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\u0e44\u0e14\u0e49\u0e43\u0e19\u0e20\u0e32\u0e22\u0e2b\u0e25\u0e31\u0e07\n\nk195 = \u0e19\u0e33\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\u0e2d\u0e2d\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk196 = \u0e19\u0e33 { $name } \u0e2d\u0e2d\u0e01\u0e44\u0e2b\u0e21?\n\nk197 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e43\u0e2b\u0e21\u0e48\n\nk198 = \u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e17\u0e33\u0e07\u0e32\u0e19 \u2192\n\nk199 = \u0e41\u0e2d\u0e1b solstone\n\nk200 = \u0e17\u0e33\u0e07\u0e32\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e44\u0e21\u0e42\u0e04\u0e23\u0e42\u0e1f\u0e19 \u0e2b\u0e19\u0e49\u0e32\u0e08\u0e2d \u0e41\u0e25\u0e30\u0e40\u0e2a\u0e35\u0e22\u0e07\u0e08\u0e32\u0e01\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e08\u0e30\u0e1b\u0e34\u0e14\u0e44\u0e27\u0e49\u0e41\u0e22\u0e01\u0e01\u0e31\u0e19\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e0a\u0e49\n\nk201 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk202 = \u0e2a\u0e34\u0e48\u0e07\u0e17\u0e35\u0e48\u0e08\u0e30\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk203 = \u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c journal\n\nk204 = \u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e35\u0e49\u0e17\u0e31\u0e1a\u0e0b\u0e49\u0e2d\u0e19\u0e01\u0e31\u0e1a journal \u0e2d\u0e37\u0e48\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e40\u0e25\u0e37\u0e2d\u0e01\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e2d\u0e37\u0e48\u0e19\n\nk205 = \u0e17\u0e38\u0e01\u0e2d\u0e22\u0e48\u0e32\u0e07\u0e17\u0e35\u0e48 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e01\u0e47\u0e1a\u0e08\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e35\u0e49\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk206 = \u0e17\u0e35\u0e48\u0e40\u0e01\u0e47\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk207 = \u0e01\u0e25\u0e31\u0e1a\u0e44\u0e1b\u0e22\u0e31\u0e07 journal \u0e43\u0e19 { $path }\n\nk208 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk209 = \u0e2d\u0e22\u0e39\u0e48\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e41\u0e25\u0e30\u0e40\u0e01\u0e47\u0e1a\u0e17\u0e38\u0e01\u0e2d\u0e22\u0e48\u0e32\u0e07\u0e17\u0e35\u0e48\u0e2a\u0e48\u0e07\u0e40\u0e02\u0e49\u0e32\u0e21\u0e32\n\nk210 = \u0e04\u0e33\u0e02\u0e2d\u0e17\u0e35\u0e48\u0e2a\u0e48\u0e07\u0e44\u0e1b\u0e22\u0e31\u0e07\u0e42\u0e21\u0e40\u0e14\u0e25\u0e08\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e25\u0e37\u0e2d\u0e01 \"\u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e15\u0e48\u0e2d\" \u0e23\u0e30\u0e1a\u0e1a\u0e08\u0e30\u0e40\u0e23\u0e34\u0e48\u0e21\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\n\nk211 = \u0e1b\u0e49\u0e2d\u0e19\u0e0a\u0e37\u0e48\u0e2d\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e1b\u0e47\u0e19\u0e02\u0e49\u0e2d\u0e04\u0e27\u0e32\u0e21\u0e18\u0e23\u0e23\u0e21\u0e14\u0e32\n\nk212 = \u0e1b\u0e49\u0e2d\u0e19\u0e0a\u0e37\u0e48\u0e2d \u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e1e\u0e32\u0e18\u0e44\u0e1f\u0e25\u0e4c\n\nk213 = \u0e1b\u0e49\u0e2d\u0e19\u0e0a\u0e37\u0e48\u0e2d\u0e17\u0e35\u0e48\u0e04\u0e38\u0e13\u0e43\u0e0a\u0e49\u0e40\u0e23\u0e35\u0e22\u0e01 \u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e1b\u0e49\u0e32\u0e22\u0e01\u0e33\u0e01\u0e31\u0e1a\u0e17\u0e31\u0e48\u0e27\u0e44\u0e1b journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e0a\u0e49\u0e0a\u0e37\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e41\u0e22\u0e01\u0e04\u0e38\u0e13\u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01\u0e04\u0e19\u0e2d\u0e37\u0e48\u0e19\n\nk214 = \u0e1b\u0e49\u0e2d\u0e19\u0e0a\u0e37\u0e48\u0e2d\u0e17\u0e35\u0e48\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e43\u0e2b\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e0a\u0e49\n\nk215 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e0a\u0e49\u0e0a\u0e37\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e43\u0e19\u0e2a\u0e23\u0e38\u0e1b\u0e41\u0e25\u0e30\u0e02\u0e49\u0e2d\u0e04\u0e27\u0e32\u0e21\u0e16\u0e2d\u0e14\u0e40\u0e2a\u0e35\u0e22\u0e07 \u0e41\u0e25\u0e30\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e41\u0e22\u0e01\u0e41\u0e22\u0e30\u0e27\u0e48\u0e32\u0e40\u0e2a\u0e35\u0e22\u0e07\u0e44\u0e2b\u0e19\u0e40\u0e1b\u0e47\u0e19\u0e40\u0e2a\u0e35\u0e22\u0e07\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e04\u0e38\u0e13\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e44\u0e14\u0e49\u0e17\u0e38\u0e01\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e43\u0e19\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk216 = \u0e0a\u0e37\u0e48\u0e2d\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk217 = \u0e0a\u0e37\u0e48\u0e2d\u0e08\u0e23\u0e34\u0e07 \u0e2b\u0e23\u0e37\u0e2d\u0e0a\u0e37\u0e48\u0e2d\u0e17\u0e35\u0e48\u0e04\u0e38\u0e13\u0e43\u0e0a\u0e49\u0e40\u0e23\u0e35\u0e22\u0e01\n\nk218 = \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk219 = \u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e08\u0e32\u0e01\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk220 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\u0e42\u0e14\u0e22\u0e2d\u0e31\u0e15\u0e42\u0e19\u0e21\u0e31\u0e15\u0e34\u0e2b\u0e25\u0e31\u0e07\u0e08\u0e32\u0e01\u0e04\u0e38\u0e13\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk221 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk222 = \u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e17\u0e35\u0e48 { $n } \u0e08\u0e32\u0e01 8\n\nk223 = \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e2b\u0e22\u0e38\u0e14\u0e25\u0e07\u0e01\u0e48\u0e2d\u0e19\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk224 = \u0e2d\u0e32\u0e08\u0e43\u0e0a\u0e49\u0e40\u0e27\u0e25\u0e32\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48\n\nk225 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e27\u0e48\u0e32\u0e08\u0e30\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e41\u0e1a\u0e1a\u0e43\u0e14 \u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e19\u0e35\u0e49\u0e01\u0e33\u0e2b\u0e19\u0e14\u0e41\u0e04\u0e48\u0e27\u0e48\u0e32\u0e08\u0e30\u0e43\u0e2b\u0e49\u0e04\u0e34\u0e14\u0e17\u0e35\u0e48\u0e44\u0e2b\u0e19\n\nk226 = \u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\n\nk227 = \u0e0a\u0e48\u0e27\u0e22\u0e43\u0e2b\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e17\u0e33\u0e04\u0e27\u0e32\u0e21\u0e40\u0e02\u0e49\u0e32\u0e43\u0e08\u0e2a\u0e34\u0e48\u0e07\u0e17\u0e35\u0e48\u0e40\u0e01\u0e47\u0e1a\u0e44\u0e27\u0e49 \u0e04\u0e38\u0e13\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e44\u0e14\u0e49\u0e27\u0e48\u0e32\u0e08\u0e30\u0e43\u0e2b\u0e49\u0e04\u0e34\u0e14\u0e17\u0e35\u0e48\u0e44\u0e2b\u0e19\u0e23\u0e30\u0e2b\u0e27\u0e48\u0e32\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e2b\u0e23\u0e37\u0e2d\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e20\u0e32\u0e22\u0e2b\u0e25\u0e31\u0e07\n\nk228 = \u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\u0e40\u0e01\u0e34\u0e14\u0e02\u0e36\u0e49\u0e19\u0e17\u0e35\u0e48\u0e44\u0e2b\u0e19?\n\nk229 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk230 = \u0e41\u0e2a\u0e14\u0e07\u0e43\u0e19 File Explorer\n\nk231 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08\n\nk232 = { $i18nCategory ->\n   *[other] { NUMBER($quantity, useGrouping: 0) } \u0e44\u0e1a\u0e15\u0e4c\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \u0e40\u0e23\u0e34\u0e48\u0e21\n\nk238 = \u0e40\u0e1b\u0e34\u0e14 journal \u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\n\nk239 = \u0e01\u0e32\u0e23\u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk240 = \u0e2d\u0e48\u0e32\u0e19\u0e2a\u0e16\u0e32\u0e19\u0e30 journal \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk241 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e42\u0e21\u0e40\u0e14\u0e25\n\nk242 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk243 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e42\u0e21\u0e40\u0e14\u0e25\n\nk244 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e15\u0e23\u0e35\u0e22\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk245 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk246 = \u0e2b\u0e22\u0e38\u0e14\n\nk247 = journal\n\nk248 = \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk249 = \u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\n\nk250 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e17\u0e35\u0e48\u0e44\u0e21\u0e48\u0e21\u0e35\u0e0a\u0e37\u0e48\u0e2d\n\nk251 = \u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk252 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e2d\u0e31\u0e15\u0e42\u0e19\u0e21\u0e31\u0e15\u0e34\n\nk253 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\n\nk254 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e2d\u0e31\u0e15\u0e42\u0e19\u0e21\u0e31\u0e15\u0e34\n\nk255 = \u0e41\u0e2d\u0e1b journal \u0e08\u0e30\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\n\nk256 = \u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $target } \u0e1e\u0e23\u0e49\u0e2d\u0e21\u0e43\u0e2b\u0e49\u0e43\u0e0a\u0e49\u0e07\u0e32\u0e19\u0e41\u0e25\u0e49\u0e27\n\nk257 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk258 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\n\nk259 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u2026\n\nk260 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e41\u0e25\u0e49\u0e27 \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e21\u0e35\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19\u0e43\u0e2b\u0e21\u0e48\u0e01\u0e27\u0e48\u0e32\u0e2b\u0e23\u0e37\u0e2d\u0e44\u0e21\u0e48\u2026\n\nk261 = \u0e17\u0e38\u0e01\u0e27\u0e31\u0e19\n\nk262 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e04\u0e34\u0e14\u0e04\u0e48\u0e32\u0e1a\u0e23\u0e34\u0e01\u0e32\u0e23\u0e15\u0e32\u0e21\u0e1b\u0e23\u0e34\u0e21\u0e32\u0e13\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\n\nk263 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e43\u0e2b\u0e49\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\n\nk264 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e01\u0e33\u0e25\u0e31\u0e07\u0e43\u0e0a\u0e49\u0e42\u0e23\u0e21\u0e21\u0e34\u0e48\u0e07\n\nk265 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\u0e27\u0e48\u0e32\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e43\u0e2b\u0e49\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\u0e2b\u0e23\u0e37\u0e2d\u0e44\u0e21\u0e48\n\nk266 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\n\nk267 = \u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e08\u0e30\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e08\u0e30\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk268 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14 { $target }\n\nk269 = journal \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk270 = journal \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08 \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk271 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08\n\nk272 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk273 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08 \u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk274 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08\n\nk275 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48 journal \u0e08\u0e30\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e23\u0e34\u0e48\u0e21\u0e41\u0e2d\u0e1b journal \u0e04\u0e23\u0e31\u0e49\u0e07\u0e16\u0e31\u0e14\u0e44\u0e1b\n\nk276 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e41\u0e25\u0e49\u0e27 \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk277 = \u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk278 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk279 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e23\u0e34\u0e48\u0e21\n\nk280 = journal { $version }\n\nk281 = \u0e1a\u0e48\u0e2d\u0e22\u0e41\u0e04\u0e48\u0e44\u0e2b\u0e19\n\nk282 = \u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\n\nk283 = \u0e41\u0e2d\u0e1b journal \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\n\nk284 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07 { $downloaded }\n\nk285 = \u0e40\u0e21\u0e37\u0e48\u0e2d\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48\n\nk286 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d { $relative }\n\nk287 = \u0e17\u0e38\u0e01\u0e40\u0e14\u0e37\u0e2d\u0e19\n\nk288 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e04\u0e22\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\n\nk289 = \u0e1a\u0e31\u0e19\u0e17\u0e36\u0e01\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e1f\u0e25\u0e4c\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e2d\u0e1b\u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk290 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e2a\u0e48\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e01\u0e32\u0e23\u0e43\u0e0a\u0e49\u0e07\u0e32\u0e19 \u0e01\u0e32\u0e23\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e08\u0e30\u0e14\u0e36\u0e07\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\u0e08\u0e30\u0e17\u0e33\u0e07\u0e32\u0e19\u0e40\u0e09\u0e1e\u0e32\u0e30\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e44\u0e21\u0e48\u0e21\u0e35\u0e02\u0e49\u0e2d\u0e08\u0e33\u0e01\u0e31\u0e14\n\nk291 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e41\u0e25\u0e49\u0e27 journal \u0e08\u0e30\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e23\u0e34\u0e48\u0e21\u0e41\u0e2d\u0e1b journal \u0e04\u0e23\u0e31\u0e49\u0e07\u0e16\u0e31\u0e14\u0e44\u0e1b\n\nk292 = \u0e25\u0e2d\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk293 = \u0e25\u0e2d\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk294 = \u0e1a\u0e34\u0e25\u0e14\u0e4c\u0e19\u0e35\u0e49\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e40\u0e2d\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk295 = \u0e43\u0e0a\u0e49\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk296 = journal \u0e40\u0e1b\u0e47\u0e19\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e41\u0e25\u0e49\u0e27\n\nk297 = \u0e17\u0e38\u0e01\u0e2a\u0e31\u0e1b\u0e14\u0e32\u0e2b\u0e4c\n\nk298 = \u0e40\u0e01\u0e34\u0e14\u0e2d\u0e30\u0e44\u0e23\u0e02\u0e36\u0e49\u0e19\n\nk299 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\n",
"my": "k0 = \u1005\u1000\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\n\nk1 = \u1010\u102c\u1019\u102e\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\n\nk2 = \u1018\u102c\u1010\u1005\u103a\u1001\u102f\u1019\u103e \u1014\u1031\u101b\u102c\u1019\u101b\u103d\u103e\u1031\u1037\u1015\u102b\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1024\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1021\u1019\u103c\u1032\u101b\u103e\u102d\u1001\u1032\u1037\u101e\u100a\u103a\u104b\n\nk3 = \u1021\u101b\u1014\u103a\u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u1001\u103c\u1004\u103a\u1038\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1000\u102c\u1000\u103d\u101a\u103a\u1015\u1031\u1038\u101e\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1015\u102b\u104b\n\nk4 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\n\nk5 = solstone\n\nk6 = \u1018\u101b\u1031\u102c\u1000\u103a\u1007\u102c \u1019\u1015\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk7 = \u1015\u103c\u102e\u1038\u101e\u103d\u102c\u1038\u101c\u103b\u103e\u1004\u103a \u1024\u101d\u1004\u103a\u1038\u1012\u102d\u102f\u1038\u1000 \u1014\u1031\u102c\u1000\u103a\u1021\u1006\u1004\u1037\u103a\u101e\u102d\u102f\u1037 \u101b\u1031\u102c\u1000\u103a\u1019\u100a\u103a\u104b\n\nk8 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1018\u101b\u1031\u102c\u1000\u103a\u1007\u102c\u1010\u103d\u1004\u103a \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1015\u102b\n\nk9 = \u1015\u101a\u103a\u1016\u103b\u1000\u103a\n\nk10 = \u101b\u103d\u1031\u1038\n\nk11 = \u1015\u102d\u1010\u103a\n\nk12 = \u1024\u101e\u100a\u103a\u1019\u103e\u102c \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103c\u1005\u103a\u101e\u100a\u103a\n\nk13 = \u1006\u1000\u103a\u101c\u102f\u1015\u103a\n\nk14 = solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101c\u102f\u1015\u103a\n\nk15 = \u1000\u1030\u1038\u101a\u1030\u1015\u103c\u102e\u1038 \u2713\n\nk16 = \u1000\u1030\u1038\u101a\u1030\u1015\u103c\u102e\u1038\n\nk17 = \u1000\u1030\u1038\u101a\u1030\n\nk18 = \u1000\u1030\u1038\u101a\u1030\u1019\u101b\u1015\u102b\u104b \u1005\u102c\u101e\u102c\u1038\u1000\u102d\u102f \u101b\u103d\u1031\u1038\u1015\u103c\u102e\u1038 \u1000\u1030\u1038\u101a\u1030\u1015\u102b\u104b\n\nk19 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a \u1000\u1030\u1038\u101a\u1030\n\nk20 = { $time } \u1021\u1000\u103c\u102c\u1010\u103d\u1004\u103a \u101e\u1000\u103a\u1010\u1019\u103a\u1038\u1000\u102f\u1014\u103a\u1019\u100a\u103a\n\nk21 = \u1005\u1000\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1015\u102b\u1000 \u1011\u102d\u102f\u1005\u1000\u103a\u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u100a\u103a\u104b\n\nk22 = \u1005\u1000\u103a \u1019\u101b\u103e\u102d\u101e\u1031\u1038\u1015\u102b\n\nk23 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\n\nk24 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk25 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1015\u103c\u102e\u1038\u1019\u103e \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk26 = \u1002\u103b\u102c\u1014\u101a\u103a \u1019\u101c\u100a\u103a\u1015\u1010\u103a\u1015\u102b\n\nk27 = \u1021\u1001\u103c\u102c\u1038\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u1005\u103a\u1001\u102f\n\nk28 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\n\nk29 = \u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1012\u1005\u103a\u1001\u103a\u1015\u1019\u102c\u100f\n\nk30 = \u1019\u101c\u100a\u103a\u1015\u1010\u103a\u1015\u102b\n\nk31 = \u1019\u101c\u100a\u103a\u1015\u1010\u103a\u1015\u102b\n\nk32 = \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk33 = \u1005\u1010\u1004\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk34 = \u101b\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk35 = \u101b\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk36 = windows \u1021\u1010\u103d\u1000\u103a solstone \u1021\u1000\u103a\u1015\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk37 = { $total } \u1001\u102f\u1021\u1014\u1000\u103a { $done } \u1001\u102f\n\nk38 = task_installed \u101e\u100a\u103a boolean \u1016\u103c\u1005\u103a\u101b\u1019\u100a\u103a\n\nk39 = \u1021\u1000\u103c\u1031\u102c\u1004\u103a\u1038\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1019\u1015\u103c\u1031\u102c\u1015\u102b\n\nk40 = { \"solstone journal\" } \u1000\u102d\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1019\u101b\u1015\u102b: { $error }\n\nk41 = \u1002\u103b\u102c\u1014\u101a\u103a \u1000\u103d\u1014\u103a\u1019\u1014\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk42 = \u1024\u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101e\u100a\u103a \u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1015\u103c\u1004\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk43 = \u1005\u102e\u1038\u1006\u1004\u103a\u1038\u1019\u103e\u102f \u101b\u100a\u103a\u101b\u103d\u101a\u103a\u1001\u103b\u1000\u103a { $intent } \u1000\u102d\u102f \u1019\u101e\u102d\u1015\u102b\n\nk44 = \u1011\u102d\u102f\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk45 = \u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032 \u101b\u103d\u1031\u1038\u1001\u103b\u101a\u103a\u101e\u100a\u1037\u103a \u101d\u1004\u103a\u1038\u1012\u102d\u102f\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk46 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101b\u102c \u1014\u1031\u101b\u102c\u1000\u102d\u102f \u101b\u103d\u1031\u1038\u1015\u102b\n\nk47 = solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\u1015\u103c\u102e\u1038\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u101b\u1014\u103a \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk48 = \u1021\u1000\u103a\u1015\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1000\u103b\u1031\u102c\u103a\u1019\u101b\u1015\u102b\u104b \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u101b\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1015\u103c\u102e\u1038 \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk49 = solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101c\u102f\u1015\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk50 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036\u1000\u102d\u102f \u1018\u102d\u102f\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1016\u103c\u1005\u103a \u1019\u101b\u101b\u103e\u102d\u1015\u102b\n\nk51 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036 \u1019\u103b\u102c\u1038\u101c\u103d\u1014\u103a\u1038\u101e\u100a\u103a\n\nk52 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036\u1019\u103b\u102c\u1038 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk53 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk54 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a \u1021\u101b\u103d\u101a\u103a\u1021\u1005\u102c\u1038 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk55 = { $side } px \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036\u1000 { $side } px PNG \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk56 = \u1019\u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1021\u101b\u103d\u101a\u103a\u1021\u1005\u102c\u1038 { $side }\n\nk57 = \u101a\u1004\u103a\u1038\u101e\u100a\u103a \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u101c\u102d\u1015\u103a\u1005\u102c \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk58 = \u1002\u103b\u102c\u1014\u101a\u103a \u1019\u1010\u102f\u1036\u1037\u1015\u103c\u1014\u103a\u1015\u102b\n\nk59 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 { $status } \u101f\u102f \u1015\u103c\u1014\u103a\u1016\u103c\u1031\u101e\u100a\u103a\n\nk60 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a \u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1019\u1010\u102f\u1036\u1037\u1015\u103c\u1014\u103a\u1001\u1032\u1037\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk61 = \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1000 \u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1015\u103c\u1004\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk62 = \u1021\u1001\u103c\u102c\u1038 \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1001\u103b\u1000\u103a\u1010\u1005\u103a\u1001\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1014\u1031\u1015\u103c\u102e\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1015\u103c\u102e\u1038\u1006\u102f\u1036\u1038\u101e\u100a\u103a\u1021\u1011\u102d \u1005\u1031\u102c\u1004\u1037\u103a\u1015\u103c\u102e\u1038 \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk63 = \u1024\u1005\u102c\u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1000\u102d\u102f \u1021\u1000\u103a\u1015\u103a\u1000 \u1016\u103d\u1004\u1037\u103a\u1019\u1015\u1031\u1038\u1015\u102b\n\nk64 = \u101a\u1004\u103a\u1038\u101e\u100a\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk65 = on \u1015\u102b\u101b\u102c\u1019\u102e\u1010\u102c \u1019\u1015\u102b\u1015\u102b\n\nk66 = \u1002\u103b\u102c\u1014\u101a\u103a\u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u104d\u1019\u101b\u1015\u102b\u104b \u1021\u1000\u103a\u1015\u103a \u1006\u1000\u103a\u1010\u1004\u103a\u1016\u102d\u102f\u1004\u103a\u1000\u102d\u102f \u1005\u1005\u103a\u1015\u103c\u102e\u1038 \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk67 = \u1019\u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u101c\u103d\u103e\u1032\u1015\u102d\u102f\u1037\u101b\u102c\u1014\u1031\u101b\u102c\n\nk68 = \u1010\u1031\u102c\u1004\u103a\u1038\u1006\u102d\u102f\u1001\u103b\u1000\u103a { $command } \u1000\u102d\u102f \u1019\u101e\u102d\u1015\u102b\n\nk69 = { $method } { $path } \u101e\u100a\u103a \u1021\u1000\u103a\u1015\u103a\u101e\u102f\u1036\u1038 \u1002\u103b\u102c\u1014\u101a\u103a \u101c\u1019\u103a\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk70 = \u1024 PC \u1010\u103d\u1004\u103a Microsoft Edge WebView2 Runtime \u1019\u101b\u103e\u102d\u1015\u102b\u104b Microsoft \u1011\u1036\u1019\u103e WebView2 Runtime \u1000\u102d\u102f \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1015\u103c\u102e\u1038 journal \u1000\u102d\u102f \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk71 = \u1024\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1010\u103d\u1004\u103a \u1005\u1000\u103a\u101e\u102f\u1036\u1038 \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1001\u103b\u1000\u103a\u1019\u103b\u102c\u1038 \u1019\u101b\u1015\u102b\n\nk72 = \u1002\u103b\u102c\u1014\u101a\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u1019\u102e solstone \u1021\u1000\u103a\u1015\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1015\u102b\u104b\n\nk73 = \u1021\u1000\u103a\u1015\u103a\u104f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031\u1000\u102d\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u101b\u101e\u1016\u103c\u1004\u1037\u103a \u101a\u1001\u102f \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u104d \u1019\u101b\u1015\u102b\u104b \u1015\u103c\u1014\u103a\u1005\u1005\u103a\u101b\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1015\u103c\u102e\u1038 \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b \u1006\u1000\u103a\u101c\u1000\u103a \u101e\u1031\u102c\u1037\u1001\u1010\u103a\u1014\u1031\u1015\u102b\u1000 \u1015\u1036\u1037\u1015\u102d\u102f\u1038\u1000\u1030\u100a\u102e\u1019\u103e\u102f\u1011\u1036 \u1006\u1000\u103a\u101e\u103d\u101a\u103a\u1015\u102b\u104b\n\nk74 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u102c\u101e\u102c\u1038\u104f JSON \u1019\u1019\u103e\u1014\u103a\u1015\u102b: { $error }\n\nk75 = \u1024\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1006\u1004\u1037\u103a\u1005\u1009\u103a \u1019\u101b\u1015\u102b\n\nk76 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b: { $error }\n\nk77 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk78 = \u1002\u103b\u102c\u1014\u101a\u103a\u104f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031\u1000\u102d\u102f \u1016\u1010\u103a\u1019\u101b\u1015\u102b\n\nk79 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1019\u1015\u103c\u102e\u1038\u1015\u102b\n\nk80 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1019\u1015\u103c\u102e\u1038\u1015\u102b: { $error }\n\nk81 = windows \u1000 { $target } \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\n\nk82 = \u1011\u102d\u102f\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b\n\nk83 = \u1005\u1014\u1005\u103a\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u1037\u103a \u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b (windows \u1021\u1019\u103e\u102c\u1038 { $opened })\n\nk84 = \u1005\u1014\u1005\u103a\u1011\u1032\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1016\u103d\u1004\u1037\u103a\u1019\u100a\u1037\u103a \u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk85 = \u1005\u1014\u1005\u103a\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u1037\u103a \u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u1019\u101b\u1015\u102b (windows \u1021\u1019\u103e\u102c\u1038 { $result })\n\nk86 = \u1005\u1014\u1005\u103a\u1011\u1032\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1016\u103d\u1004\u1037\u103a\u1019\u100a\u1037\u103a \u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk87 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1021\u1001\u103c\u1031\u1021\u1014\u1031 \u1019\u1016\u1031\u102c\u103a\u1015\u103c\u1015\u102b\n\nk88 = \u1019\u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1001\u103c\u1031\u1021\u1014\u1031 \u1016\u103d\u1032\u1037\u1005\u100a\u103a\u1038\u1015\u102f\u1036 { $schema }\n\nk89 = \u1024\u1021\u1006\u1004\u1037\u103a\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk90 = \u1010\u102c\u1019\u102e\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b: { $error }\n\nk91 = \u1010\u102c\u1019\u102e\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk92 = \u1019\u101e\u102d\u101e\u1031\u102c \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f \u101b\u103d\u1031\u1038\u1001\u103b\u101a\u103a\u1001\u103b\u1000\u103a\n\nk93 = \u1024\u1005\u1000\u103a\u1010\u103d\u1004\u103a \u1005\u1000\u103a\u1010\u103d\u1004\u103a\u1038 \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f \u1019\u101b\u1015\u102b\n\nk94 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000 \u104e\u1004\u103a\u1038\u104f \u101d\u1004\u103a\u1038\u1012\u102d\u102f\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b{ \"\\u000a\" }{ $reason }\n\nk95 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u101e\u100a\u103a \u104e\u1004\u103a\u1038\u104f \u101d\u1004\u103a\u1038\u1012\u102d\u102f\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1001\u1032\u1037\u1015\u102b\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u103c\u102e\u1038 \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk96 = \u1021\u1001\u103c\u1031\u1021\u1014\u1031\n\nk97 = \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk98 = \u1024\u1021\u1000\u103a\u1015\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101c\u100a\u103a\u1015\u1010\u103a\u1005\u1031\u101e\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a\u1000 \u1018\u101b\u1031\u102c\u1000\u103a\u1007\u102c\u1011\u1032\u1010\u103d\u1004\u103a \u1015\u103d\u1004\u1037\u103a\u101e\u100a\u103a\u104b\n\nk99 = \u1002\u103b\u102c\u1014\u101a\u103a \u1021\u1000\u103b\u1009\u103a\u1038\u1001\u103b\u102f\u1015\u103a\n\nk100 = \u1002\u103b\u102c\u1014\u101a\u103a \u1010\u103d\u1031\u1037\u101b\u103e\u102d\u101e\u100a\u103a\n\nk101 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a { $relative }\n\nk102 = \u1001\u102f\u1014\u1000 \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1011\u102c\u1038\u101e\u100a\u103a\n\nk103 = \u1001\u102f\u1014\u1000 \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1011\u102c\u1038\u101e\u100a\u103a \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk104 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a { $relative } \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk105 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a \u1019\u101e\u102d\u1015\u102b\n\nk106 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a \u1019\u101e\u102d\u1015\u102b \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk107 = \u1005\u1000\u103a\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1021\u101e\u1005\u103a \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk108 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a \u101e\u1000\u103a\u1010\u1019\u103a\u1038\u1000\u102f\u1014\u103a\u101e\u103d\u102c\u1038\u101e\u100a\u103a\n\nk109 = \u1016\u102d\u102f\u1004\u103a\u101e\u102d\u1019\u103a\u1038\u101b\u102c \u1014\u1031\u101b\u102c\n\nk110 = \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101b\u1014\u103a solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1015\u102b \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1011\u102d\u102f\u1021\u1006\u1004\u1037\u103a\u1000\u102d\u102f \u1000\u103b\u1031\u102c\u103a\u1015\u102b\u104b \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1014\u1031\u102c\u1000\u103a\u1019\u103e \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk111 = \u1021\u1000\u103a\u1015\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1000\u103b\u1031\u102c\u103a\n\nk112 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1019\u100a\u103a\u104b\n\nk113 = \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u104f \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1000\u102d\u102f \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u1015\u103c\u1014\u103a\u101a\u1030\u101c\u103b\u103e\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u101e\u1005\u103a\u1000 \u101a\u1004\u103a\u1038\u1019\u102d\u1010\u1039\u1010\u1030\u1000\u102d\u102f \u1006\u1000\u103a\u101e\u102f\u1036\u1038\u1019\u100a\u103a\u104b \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u103d\u1004\u103a \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1019\u1001\u103b\u1004\u103a\u1038 \u1021\u101b\u1014\u103a\u101e\u102d\u1019\u103a\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1019\u100a\u103a\u104b\n\nk114 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1001\u103c\u102c\u1038\u1002\u103b\u102c\u1014\u101a\u103a\u1019\u103b\u102c\u1038\n\nk115 = \u1014\u103e\u1005\u103a\u1001\u102f\u101c\u102f\u1036\u1038\u1010\u103d\u1004\u103a \u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038 \u1010\u1030\u101e\u1016\u103c\u1004\u1037\u103a \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000 \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u1037\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u100a\u103a\u104b\n\nk116 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a sol pbc \u101c\u100a\u103a\u1015\u1010\u103a\u1015\u1031\u1038\u101e\u100a\u1037\u103a \u1024 \u1000\u102f\u1012\u103a\u101d\u103e\u1000\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1000\u102d\u102f \u1019\u103b\u103e\u101e\u102f\u1036\u1038\u101e\u100a\u103a\u104b \u1010\u1005\u103a\u1001\u102f\u101e\u102c \u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u103d\u1004\u103a \u1021\u101b\u1014\u103a\u101e\u102d\u1019\u103a\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u102b\u1000 \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1010\u103d\u1004\u103a \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk117 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u101e\u1005\u103a \u1005\u1010\u1004\u103a\n\nk118 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101c\u1032\u1018\u1032 \u1000\u103b\u1014\u103a\u1019\u100a\u103a\u104b \u1014\u1031\u102c\u1000\u103a\u1010\u1005\u103a\u1006\u1004\u1037\u103a\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u104b \u1011\u102d\u102f\u1021\u1006\u1004\u1037\u103a\u1010\u103d\u1004\u103a \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1019\u103e \u1015\u103c\u1014\u103a\u101a\u1030\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk119 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u101e\u1005\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk120 = \u1002\u103b\u102c\u1014\u101a\u103a \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u103c\u102e\u1038 \u104e\u1004\u103a\u1038\u104f \u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u1011\u1032\u1010\u103d\u1004\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101c\u1032\u1018\u1032 \u1000\u103b\u1014\u103a\u1019\u100a\u103a\u104b \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1005\u1009\u103a \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1019\u103e \u1015\u103c\u1014\u103a\u101a\u1030\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1015\u103c\u1014\u103a\u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk121 = \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101e\u102f\u1036\u1038\n\nk122 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101c\u1032\u1018\u1032 \u1000\u103b\u1014\u103a\u1019\u100a\u103a\u104b \u1011\u102d\u102f\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1015\u103c\u1014\u103a\u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk123 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101e\u102f\u1036\u1038\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk124 = \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101e\u102f\u1036\u1038\n\nk125 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u1014\u103a\u1010\u102e\u1038\u101c\u102d\u102f\u1000\u103a\u101b\u1021\u1031\u102c\u1004\u103a\n\nk126 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\n\nk127 = \u1021\u1019\u103e\u1010\u103a\u1010\u101b\u1019\u103b\u102c\u1038\u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101b\u103e\u102d\u1014\u1031\u101e\u100a\u103a\u104b \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a\u101e\u100a\u103a \u1005\u1000\u103a\u1010\u102d\u102f\u1004\u103a\u1038\u1010\u103d\u1004\u103a PIN \u1019\u1015\u102b\u1018\u1032 \u1015\u103d\u1004\u1037\u103a\u1019\u100a\u103a\u104b\n\nk128 = PIN \u1016\u101a\u103a\u101b\u103e\u102c\u1038\n\nk129 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u104d\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk130 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\u104b\n\nk131 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk132 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u104a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u1019\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u101b\u101e\u1031\u1038\u1015\u102b\n\nk133 = { $first }\u104a { $second } \u00b7 { $words }\n\nk134 = \u101e\u1004\u1037\u103a\u00b7\u1002\u103b\u102c\u1014\u101a\u103a\n\nk135 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u104a \u101a\u1001\u102f \u1019\u101b\u1014\u102d\u102f\u1004\u103a\u1015\u102b\n\nk136 = \u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u00b7\u1019\u101b\u1014\u102d\u102f\u1004\u103a\n\nk137 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk138 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1015\u103c\u102f\u1015\u103c\u1004\u103a\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1015\u103c\u1014\u103a\u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1015\u102b\u104b \u1015\u103c\u102e\u1038\u101c\u103b\u103e\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1014\u103a\u1005\u1010\u1004\u103a\u1015\u102b\u104b\n\nk139 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1015\u102d\u1010\u103a\u1019\u100a\u103a\u101c\u102c\u1038\u104b \u101a\u1001\u102f \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1019\u103e\u1010\u1005\u103a\u1006\u1004\u1037\u103a \u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1005\u1000\u103a\u1010\u102d\u102f\u1004\u103a\u1038 \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1015\u103c\u1010\u103a\u1019\u100a\u103a\u104b\n\nk140 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1015\u102d\u1010\u103a\n\nk141 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk142 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a \u1016\u103d\u1004\u1037\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1000 \u1021\u1001\u103c\u102c\u1038\u1005\u1000\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u1000\u102d\u102f\u101c\u100a\u103a\u1038 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1016\u102f\u1014\u103a\u1038 \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1021\u1001\u103c\u102c\u1038\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1000\u102d\u102f \u1000\u102d\u102f\u101a\u103a\u1015\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk143 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a \u1016\u103d\u1004\u1037\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1000 \u1021\u1001\u103c\u102c\u1038\u1005\u1000\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u1000\u102d\u102f\u101c\u100a\u103a\u1038 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1016\u102f\u1014\u103a\u1038 \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1021\u1001\u103c\u102c\u1038\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1000\u102d\u102f \u1000\u102d\u102f\u101a\u103a\u1015\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b \u1011\u102d\u102f\u1037\u1014\u1031\u102c\u1000\u103a journal \u1000 \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1000\u102d\u102f \u101e\u102f\u1036\u1038\u1001\u103d\u1004\u1037\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d windows \u1000 \u1019\u1031\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u101e\u102c\u1019\u1014\u103a\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u1016\u103c\u1005\u103a\u101c\u103b\u103e\u1004\u103a \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u101b\u1019\u100a\u103a\u104b\n\nk144 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u103e\u102d\u1019\u101b\u103e\u102d\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u104d \u1019\u101b\u1001\u1032\u1037\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk145 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1001\u103d\u1004\u1037\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u101b\u1015\u102b\u104b\n\nk146 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000 \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101a\u1001\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u1015\u102b\u104b\n\nk147 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk148 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1006\u1000\u103a\u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b\n\nk149 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b windows \u1000 \u1019\u1019\u1031\u1038\u1001\u1032\u1037\u1018\u1032 \u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u101e\u1031\u1038\u101c\u103b\u103e\u1004\u103a windows \u1010\u103d\u1004\u103a \u101a\u1001\u1004\u103a\u1000 \u101b\u103d\u1031\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u101b\u102c\u1000 journal \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1006\u102d\u102f\u1037\u1011\u102c\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 Windows Security \u1011\u1032\u101b\u103e\u102d Firewall & network protection \u203a Allow an app through firewall \u1010\u103d\u1004\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk150 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1016\u103d\u1004\u1037\u103a\n\nk151 = \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1010\u1030\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1010\u102d\u102f\u1000\u103a\u101b\u102d\u102f\u1000\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk152 = \u1010\u1030\u100a\u102e\u101e\u100a\u1037\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1010\u102d\u102f\u1000\u103a\u101b\u102d\u102f\u1000\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b windows \u1000 \u1019\u1019\u1031\u1038\u1001\u1032\u1037\u1018\u1032 \u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u101e\u1031\u1038\u101c\u103b\u103e\u1004\u103a windows \u1010\u103d\u1004\u103a \u101a\u1001\u1004\u103a\u1000 \u101b\u103d\u1031\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u101b\u102c\u1000 journal \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1006\u102d\u102f\u1037\u1011\u102c\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 Windows Security \u1011\u1032\u101b\u103e\u102d Firewall & network protection \u203a Allow an app through firewall \u1010\u103d\u1004\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk153 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1011\u102d\u102f\u1006\u1000\u103a\u1010\u1004\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u101c\u103b\u103e\u1004\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a\u101c\u100a\u103a\u1038 \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u102d\u1010\u103a\u1019\u100a\u103a\u104b\n\nk154 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1011\u102d\u102f\u1006\u1000\u103a\u1010\u1004\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u101c\u103b\u103e\u1004\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a\u101c\u100a\u103a\u1038 \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u102d\u1010\u103a\u1019\u100a\u103a\u104b windows \u1000 \u1019\u1019\u1031\u1038\u1001\u1032\u1037\u1018\u1032 \u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u101e\u1031\u1038\u101c\u103b\u103e\u1004\u103a windows \u1010\u103d\u1004\u103a \u101a\u1001\u1004\u103a\u1000 \u101b\u103d\u1031\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u101b\u102c\u1000 journal \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1006\u102d\u102f\u1037\u1011\u102c\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 Windows Security \u1011\u1032\u101b\u103e\u102d Firewall & network protection \u203a Allow an app through firewall \u1010\u103d\u1004\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk155 = \u1010\u1005\u103a\u1001\u102b\u1019\u103b\u103e \u1019\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1016\u1030\u1038\u1015\u102b\n\nk156 = \u1010\u1005\u103a\u1001\u102b\u1019\u103b\u103e \u1019\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1016\u1030\u1038\u1015\u102b \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk157 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030 \u1016\u103d\u1004\u1037\u103a\n\nk158 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u102c\u1019\u103b\u1000\u103a\u1014\u103e\u102c \u1016\u103d\u1004\u1037\u103a\n\nk159 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1021\u101e\u1005\u103a \u1016\u103d\u1004\u1037\u103a\n\nk160 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\n\nk161 = try opening the page again\n\nk162 = \u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u1010\u103d\u1004\u103a \u1010\u1005\u103a\u1000\u103c\u102d\u1019\u103a\u101c\u103b\u103e\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1010\u1005\u103a\u1001\u102f\u101e\u102c \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1024\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1001\u103c\u102c\u1038\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u1010\u1005\u103a\u1001\u102f\u1000 \u104e\u1004\u103a\u1038\u104f\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101c\u100a\u103a\u1015\u1010\u103a\u1005\u1031\u1011\u102c\u1038\u101e\u100a\u103a\u104b \u1011\u102d\u102f\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101b\u1015\u103a\u101c\u102d\u102f\u1000\u103a\u101e\u100a\u1037\u103a\u1021\u1001\u102b \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1005\u1014\u1005\u103a\u1019\u103e \u1011\u103d\u1000\u103a\u101e\u100a\u1037\u103a\u1021\u1001\u102b \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk163 = \u1024\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1010\u103d\u1004\u103a \u1021\u1001\u103c\u102c\u1038\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u104f \u1002\u103b\u102c\u1014\u101a\u103a \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\n\nk166 = \u1015\u103c\u102e\u1038\u1015\u103c\u102e\n\nk167 = \"{ $label }\" \u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101a\u1001\u102f \u101d\u1004\u103a\u101b\u1031\u102c\u1000\u103a\u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\n\nk168 = \u1005\u1000\u103a\u1021\u101e\u1005\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u101e\u100a\u103a \u101a\u1001\u102f \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u1015\u103c\u102e\n\nk169 = \u1011\u102d\u102f\u1005\u1000\u103a\u1010\u103d\u1004\u103a \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1015\u103c\u1011\u102c\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1005\u1000\u103a\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1016\u103c\u1031\u1015\u102b\u104b \u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u1032\u1037\u1001\u103c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\u101e\u101c\u102c\u1038\u104b\n\nk170 = \u1011\u102d\u102f\u1005\u1000\u103a\u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1015\u103c\u1011\u102c\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u1016\u103c\u1031\u1015\u102b\u104b \u1011\u102d\u102f\u1005\u1000\u103a\u101e\u100a\u103a \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1019\u103e\u1019\u1006\u102d\u102f \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u1032\u1037\u1001\u103c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\u101e\u101c\u102c\u1038\u104b\n\nk171 = solstone \u1021\u1000\u103a\u1015\u103a\u1000 \u1019\u1031\u1038\u101c\u103b\u103e\u1004\u103a \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1015\u103c\u1011\u102c\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1016\u103c\u1031\u1015\u102b\u104b \u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u1032\u1037\u1001\u103c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\u101e\u101c\u102c\u1038\u104b\n\nk172 = \u1024\u1005\u1000\u103a\u1000\u102d\u102f \u1010\u103d\u1032\u1016\u103c\u102f\u1010\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1011\u1032\u1019\u103e \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1015\u102b\u104b\n\nk173 = \u1010\u103d\u1032\u1016\u103c\u102f\u1010\u103a\u1015\u103c\u102e\u1038\u1015\u103c\u102e\u104b \u1015\u103c\u1014\u103a\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1019\u103e\u101e\u102c \u1011\u102d\u102f\u1005\u1000\u103a\u1000 \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u1019\u100a\u103a\u104b\n\nk174 = \u1024\u1005\u1000\u103a\u1000\u102d\u102f \u1010\u103d\u1032\u1016\u103c\u102f\u1010\u103a\n\nk175 = \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u1016\u103c\u1004\u1037\u103a \u1021\u1001\u103c\u102c\u1038\u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1010\u102d\u102f\u1000\u103a\u101b\u102d\u102f\u1000\u103a \u1019\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1019\u103e\u1019\u1006\u102d\u102f \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f\u1019\u1030 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk176 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1000\u102f\u1012\u103a\n\nk177 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u103c\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\n\nk178 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1019\u100a\u1037\u103a\u1005\u1000\u103a\u1010\u103d\u1004\u103a \u1024\u1000\u102f\u1012\u103a\u1000\u102d\u102f \u1005\u1000\u1004\u103a\u1016\u1010\u103a\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk179 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u103c\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk180 = \u1024\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1000\u1030\u1038\u101a\u1030\u1011\u102c\u1038\u1015\u103c\u102e\u1038\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a solstone \u1021\u1000\u103a\u1015\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1000\u1030\u1038\u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk181 = \u1024\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1000\u1030\u1038\u101a\u1030\u1015\u103c\u102e\u1038 solstone \u1021\u1000\u103a\u1015\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1000\u1030\u1038\u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk182 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\n\nk183 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\n\nk184 = \u1015\u1004\u103a\u1019\n\nk185 = \u1016\u102d\u102f\u1004\u103a\u101e\u102d\u1019\u103a\u1038\u101b\u102c \u1014\u1031\u101b\u102c\n\nk186 = \u101c\u100a\u103a\u1015\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031\n\nk187 = \u1005\u1010\u1004\u103a\u1019\u103e\u102f\n\nk188 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038\n\nk189 = \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1019\u103b\u102c\u1038\n\nk190 = journal \u1019\u103e \u1011\u103d\u1000\u103a\n\nk191 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101b\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk192 = \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a \u1016\u103d\u1004\u1037\u103a \u2192\n\nk193 = \u1016\u101a\u103a\u101b\u103e\u102c\u1038\n\nk194 = { $name } \u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101d\u1004\u103a\u101b\u1031\u102c\u1000\u103a\u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1001\u103d\u1004\u1037\u103a \u1006\u102f\u1036\u1038\u101b\u103e\u102f\u1036\u1038\u1019\u100a\u103a\u104b \u1014\u1031\u102c\u1000\u103a\u1019\u103e \u1011\u1015\u103a\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk195 = \u1024\u1005\u1000\u103a\u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1019\u101b\u1015\u102b\n\nk196 = { $name } \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk197 = \u1015\u103c\u1014\u103a\u1005\u1010\u1004\u103a\n\nk198 = \u101c\u100a\u103a\u1015\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031 \u2192\n\nk199 = solstone \u1021\u1000\u103a\u1015\u103a\n\nk200 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1021\u101c\u102f\u1015\u103a\u101c\u102f\u1015\u103a\u101e\u100a\u103a\u104b \u1019\u102d\u102f\u1000\u103a\u1001\u101b\u102d\u102f\u1016\u102f\u1014\u103a\u1038\u104a \u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1015\u103c\u1004\u103a\u1014\u103e\u1004\u1037\u103a \u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1021\u101e\u1036\u1010\u102d\u102f\u1037\u1000\u102d\u102f \u1010\u1005\u103a\u1001\u102f\u1001\u103b\u1004\u103a\u1038 \u1016\u103d\u1004\u1037\u103a\u1019\u1001\u103b\u1004\u103a\u1038 \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b\n\nk201 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\n\nk202 = \u1024\u1021\u1006\u1004\u1037\u103a\u1010\u103d\u1004\u103a \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u100a\u1037\u103a\u1021\u101b\u102c\u1019\u103b\u102c\u1038\n\nk203 = \u1002\u103b\u102c\u1014\u101a\u103a\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\n\nk204 = \u1024\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u101e\u100a\u103a \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1001\u103c\u102c\u1038\u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1011\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u104b \u1021\u1001\u103c\u102c\u1038\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032 \u101b\u103d\u1031\u1038\u1015\u102b\u104b\n\nk205 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101e\u1019\u103b\u103e \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1024\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u1011\u1032\u1010\u103d\u1004\u103a\u101e\u102c \u101b\u103e\u102d\u1014\u1031\u1019\u100a\u103a\u104b\n\nk206 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101b\u102c \u1014\u1031\u101b\u102c\n\nk207 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a\u101e\u102d\u102f\u1037 \u1015\u103c\u1014\u103a\u101e\u103d\u102c\u1038\n\nk208 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\n\nk209 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u101b\u103e\u102d\u1015\u103c\u102e\u1038 \u1011\u100a\u1037\u103a\u101e\u1019\u103b\u103e\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101e\u100a\u103a\u104b\n\nk210 = \u1019\u1031\u102c\u103a\u1012\u101a\u103a\u1011\u1036 \u1015\u102d\u102f\u1037\u101e\u100a\u1037\u103a \u1010\u1031\u102c\u1004\u103a\u1038\u1006\u102d\u102f\u1001\u103b\u1000\u103a\u1019\u103b\u102c\u1038 \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101b\u103e\u102d\u1014\u1031\u1019\u100a\u103a\u104b \"\u1006\u1000\u103a\u101c\u102f\u1015\u103a\" \u1000\u102d\u102f \u1014\u103e\u102d\u1015\u103a\u101c\u103b\u103e\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u104b\n\nk211 = \u101e\u1004\u1037\u103a\u1021\u1019\u100a\u103a\u1000\u102d\u102f \u101b\u102d\u102f\u1038\u101b\u102d\u102f\u1038\u1005\u102c\u101e\u102c\u1038\u1021\u1016\u103c\u1005\u103a \u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk212 = \u1016\u102d\u102f\u1004\u103a\u101c\u1019\u103a\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1018\u1032 \u1021\u1019\u100a\u103a\u1010\u1005\u103a\u1001\u102f \u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk213 = \u101a\u1031\u1018\u102f\u101a\u103b \u1021\u100a\u103d\u103e\u1014\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1018\u1032 \u101e\u1004\u103a \u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u101e\u100a\u1037\u103a \u1021\u1019\u100a\u103a\u1000\u102d\u102f \u1011\u100a\u1037\u103a\u1015\u102b\u104b \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a \u101e\u1004\u1037\u103a\u1000\u102d\u102f \u1021\u1001\u103c\u102c\u1038\u101e\u1030\u1019\u103b\u102c\u1038\u1014\u103e\u1004\u1037\u103a \u1001\u103d\u1032\u1001\u103c\u102c\u1038\u101b\u1014\u103a \u1024\u1021\u1019\u100a\u103a\u1000\u102d\u102f \u101e\u102f\u1036\u1038\u101e\u100a\u103a\u104b\n\nk214 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u103d\u1004\u103a \u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1005\u1031\u101c\u102d\u102f\u101e\u100a\u1037\u103a \u1021\u1019\u100a\u103a\u1000\u102d\u102f \u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk215 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a \u1024\u1021\u1019\u100a\u103a\u1000\u102d\u102f \u1021\u1014\u103e\u1005\u103a\u1001\u103b\u102f\u1015\u103a\u1019\u103b\u102c\u1038\u1014\u103e\u1004\u1037\u103a \u1021\u101e\u1036\u1019\u103e \u1000\u1030\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1005\u102c\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u101e\u102f\u1036\u1038\u101e\u101c\u102d\u102f \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1021\u101e\u1036\u101e\u100a\u103a \u101e\u1004\u1037\u103a\u1021\u101e\u1036\u1016\u103c\u1005\u103a\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1001\u103d\u1032\u1001\u103c\u102c\u1038\u101b\u1014\u103a\u101c\u100a\u103a\u1038 \u101e\u102f\u1036\u1038\u101e\u100a\u103a\u104b \u1006\u1000\u103a\u1010\u1004\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1021\u1001\u103b\u102d\u1014\u103a\u1019\u101b\u103d\u1031\u1038 \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk216 = \u101e\u1004\u1037\u103a\u1021\u1019\u100a\u103a\n\nk217 = \u101b\u103e\u1031\u1037\u1021\u1019\u100a\u103a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u101e\u1004\u1037\u103a\u1000\u102d\u102f \u1001\u1031\u102b\u103a\u101e\u100a\u1037\u103a \u1021\u1019\u100a\u103a\n\nk218 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a\n\nk219 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1019\u103e \u1015\u103c\u1014\u103a\u101a\u1030\n\nk220 = \u1024 PC \u1011\u1032 \u101c\u1000\u103a\u1019\u103e\u1010\u103a\u1011\u102d\u102f\u1038\u101d\u1004\u103a\u1015\u103c\u102e\u1038\u1014\u1031\u102c\u1000\u103a \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u104b\n\nk221 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\n\nk222 = \u1021\u1006\u1004\u1037\u103a 8 \u1006\u1004\u1037\u103a\u1021\u1014\u1000\u103a { $n }\n\nk223 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1019\u1015\u103c\u102e\u1038\u1019\u102e \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u101e\u100a\u103a\u104b\n\nk224 = \u1010\u1005\u103a\u1019\u102d\u1014\u1005\u103a\u1001\u1014\u1037\u103a \u1000\u103c\u102c\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk225 = \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1021\u101b\u102c \u101b\u103d\u1031\u1038\u101e\u100a\u103a\u1016\u103c\u1005\u103a\u1005\u1031 \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101b\u103e\u102d\u1014\u1031\u1019\u100a\u103a\u104b \u1024\u101b\u103d\u1031\u1038\u1001\u103b\u101a\u103a\u1019\u103e\u102f\u1000 \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1019\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1000\u102d\u102f\u101e\u102c \u101e\u1010\u103a\u1019\u103e\u1010\u103a\u101e\u100a\u103a\u104b\n\nk226 = \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f\n\nk227 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1000\u103c\u1031\u102c\u1004\u103a\u1038\u1021\u101b\u102c\u1000\u102d\u102f \u1014\u102c\u1038\u101c\u100a\u103a\u1021\u1031\u102c\u1004\u103a \u1000\u1030\u100a\u102e\u1015\u1031\u1038\u101e\u100a\u103a\u104b \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1019\u100a\u103a\u1000\u102d\u102f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1005\u1009\u103a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1014\u1031\u102c\u1000\u103a\u1019\u103e \u101b\u103d\u1031\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk228 = \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f\u1000\u102d\u102f \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u101e\u1014\u100a\u103a\u1038\u104b\n\nk229 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk230 = File Explorer \u1010\u103d\u1004\u103a \u1015\u103c\n\nk231 = \u1005\u1014\u1005\u103a\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b\n\nk232 = { $i18nCategory ->\n   *[other] { NUMBER($quantity, useGrouping: 0) } \u1018\u102d\u102f\u1000\u103a\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \u1005\u1010\u1004\u103a\n\nk238 = \u101c\u1000\u103a\u1019\u103e\u1010\u103a\u1011\u102d\u102f\u1038\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\n\nk239 = \u1005\u1010\u1004\u103a\u1019\u103e\u102f\n\nk240 = \u1002\u103b\u102c\u1014\u101a\u103a \u1021\u1001\u103c\u1031\u1021\u1014\u1031\u1000\u102d\u102f \u1016\u1010\u103a\u1019\u101b\u1015\u102b\n\nk241 = \u1019\u1031\u102c\u103a\u1012\u101a\u103a\u1000\u102d\u102f \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk242 = \u1024 PC \u1000\u102d\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u1014\u1031\u101e\u100a\u103a\n\nk243 = \u1019\u1031\u102c\u103a\u1012\u101a\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1014\u1031\u101e\u100a\u103a\n\nk244 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1004\u103a\u1006\u1004\u103a\u1014\u1031\u101e\u100a\u103a\n\nk245 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1014\u1031\u101e\u100a\u103a\n\nk246 = \u101b\u1015\u103a\n\nk247 = journal\n\nk248 = \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\n\nk249 = \u1019\u101e\u102d\u101b\u101e\u1031\u1038\u1015\u102b\n\nk250 = \u1021\u1019\u100a\u103a\u1019\u101b\u103e\u102d\u101e\u100a\u1037\u103a \u1005\u1000\u103a\n\nk251 = \u1011\u102d\u102f\u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1001\u103b\u1000\u103a\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk252 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1005\u1005\u103a\u1006\u1031\u1038\n\nk253 = \u1014\u1031\u102c\u1000\u103a\u1001\u1036\u1010\u103d\u1004\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038 \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk254 = \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038\n\nk255 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1001\u103b\u102d\u1014\u103a\u1010\u103d\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000 \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1010\u103d\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1019\u100a\u103a\u104b\n\nk256 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $target } \u101b\u101b\u103e\u102d\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u1015\u103c\u102e\n\nk257 = \u1015\u103c\u1014\u103a\u1005\u1005\u103a\n\nk258 = \u101a\u1001\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u102b\n\nk259 = \u1005\u1005\u103a\u1006\u1031\u1038\u1014\u1031\u101e\u100a\u103a\u2026\n\nk260 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1015\u103c\u102e\u104b \u1015\u102d\u102f\u101e\u1005\u103a\u101e\u100a\u1037\u103a \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 \u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1005\u1005\u103a\u1006\u1031\u1038\u1014\u1031\u101e\u100a\u103a\u2026\n\nk261 = \u1014\u1031\u1037\u1010\u102d\u102f\u1004\u103a\u1038\n\nk262 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1010\u103d\u1004\u103a \u1012\u1031\u1010\u102c\u101e\u102f\u1036\u1038\u1005\u103d\u1032\u1019\u103e\u102f \u1010\u102d\u102f\u1004\u103a\u1038\u1010\u102c\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk263 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1010\u103d\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u101b\u1014\u103a \u1001\u103d\u1004\u1037\u103a\u1019\u1015\u103c\u102f\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk264 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 roaming \u101e\u102f\u1036\u1038\u1014\u1031\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk265 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1010\u103d\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u101b\u1014\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1019\u1015\u103c\u102f \u1019\u101e\u102d\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk266 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk267 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1021\u101e\u1005\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u1019\u1015\u103c\u102e\u1038\u1019\u1001\u103b\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u1006\u1032 \u1016\u103c\u1005\u103a\u1019\u100a\u103a\u104b\n\nk268 = { $target } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1014\u1031\u101e\u100a\u103a\n\nk269 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u103e\u102f\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u1019\u101e\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u104b\n\nk270 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u103e\u102f\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u1019\u101e\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u104b \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1014\u1031\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk271 = \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u103e\u102f \u1019\u1021\u1031\u102c\u1004\u103a\u1019\u103c\u1004\u103a\u1015\u102b\n\nk272 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1015\u103c\u102e\u1038\u1015\u102b\u104b\n\nk273 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1015\u103c\u102e\u1038\u1015\u102b\u104b \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u1006\u1032 \u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk274 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1021\u1031\u102c\u1004\u103a\u1019\u103c\u1004\u103a\u1015\u102b\n\nk275 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1014\u1031\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a \u1014\u1031\u102c\u1000\u103a\u1010\u1005\u103a\u1000\u103c\u102d\u1019\u103a \u1005\u1010\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1019\u100a\u103a\u104b\n\nk276 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1019\u101b\u103e\u102d\u1010\u1031\u102c\u1037\u1015\u102b\u104b \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1015\u103c\u1014\u103a\u1005\u1005\u103a\u1015\u102b\u104b\n\nk277 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1019\u1015\u103c\u102e\u1038\u1015\u102b\n\nk278 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b\u104b \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1014\u1031\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk279 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1019\u1005\u1010\u1004\u103a\u1001\u1032\u1037\u1015\u102b\n\nk280 = journal { $version }\n\nk281 = \u1019\u100a\u103a\u1019\u103b\u103e\u1019\u1000\u103c\u102c\u1001\u100f\n\nk282 = \u101a\u1001\u102f \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\n\nk283 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000 \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1014\u1031\u101e\u100a\u103a\u104b\n\nk284 = { $downloaded } \u1000\u102d\u102f \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1014\u1031\u101e\u100a\u103a\n\nk285 = \u1001\u102f\u1014\u1000\n\nk286 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1001\u103b\u102d\u1014\u103a { $relative }\n\nk287 = \u101c\u1010\u102d\u102f\u1004\u103a\u1038\n\nk288 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1010\u1005\u103a\u1001\u102b\u1019\u103b\u103e \u1019\u1005\u1005\u103a\u1006\u1031\u1038\u1016\u1030\u1038\u1015\u102b\n\nk289 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1006\u1000\u103a\u1010\u1004\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u1019\u101b\u1015\u102b\u104b \u1021\u1000\u103a\u1015\u103a\u1006\u1000\u103a\u1010\u1004\u103a\u1016\u102d\u102f\u1004\u103a\u1000\u102d\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk290 = \u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1019\u103e\u102f\u1021\u1001\u103b\u1000\u103a\u1021\u101c\u1000\u103a\u1000\u102d\u102f \u1019\u1015\u102d\u102f\u1037\u1015\u102b\u104b \u1005\u1005\u103a\u1006\u1031\u1038\u101e\u100a\u1037\u103a\u1021\u1001\u102b \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u101b\u101a\u1030\u101e\u100a\u103a\u104b \u1000\u1014\u1037\u103a\u101e\u1010\u103a\u1001\u103b\u1000\u103a\u1019\u101b\u103e\u102d\u101e\u100a\u1037\u103a \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1010\u103d\u1004\u103a\u101e\u102c \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1019\u103e \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u101e\u100a\u103a\u104b\n\nk291 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1015\u103c\u102e\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a \u1014\u1031\u102c\u1000\u103a\u1010\u1005\u103a\u1000\u103c\u102d\u1019\u103a \u1005\u1010\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1019\u100a\u103a\u104b\n\nk292 = \u1015\u103c\u1014\u103a\u1005\u1005\u103a\u101b\u1014\u103a \u1011\u1015\u103a\u1005\u1019\u103a\u1038\n\nk293 = \u1015\u103c\u1014\u103a\u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk294 = \u1024\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1000 \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1019\u1005\u1005\u103a\u1006\u1031\u1038\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u104b\n\nk295 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038 \u1019\u101b\u1014\u102d\u102f\u1004\u103a\u1015\u102b\n\nk296 = \u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 \u1016\u103c\u1005\u103a\u101e\u100a\u103a\n\nk297 = \u1021\u1015\u1010\u103a\u1010\u102d\u102f\u1004\u103a\u1038\n\nk298 = \u1016\u103c\u1005\u103a\u1001\u1032\u1037\u101e\u100a\u1037\u103a\u1021\u101b\u102c\n\nk299 = \u101e\u1004\u1037\u103a\u1005\u1000\u103a\u1019\u103b\u102c\u1038\n\n",
"hi": "k0 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u090f\u0901\n\nk1 = \u091f\u0930\u094d\u092e\u093f\u0928\u0932 \u0916\u094b\u0932\u0947\u0902\n\nk2 = \u0915\u0941\u091b \u092d\u0940 \u0905\u092a\u0928\u0940 \u091c\u0917\u0939 \u0938\u0947 \u0928\u0939\u0940\u0902 \u0939\u091f\u093e\u0964 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0939\u092e\u0947\u0936\u093e \u092f\u0939\u0940\u0902 \u0925\u093e\u0964\n\nk3 = \u092c\u0948\u0915\u0905\u092a \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0938\u0941\u0930\u0915\u094d\u0937\u093f\u0924 \u0930\u0916\u0924\u093e \u0939\u0948\u0964 \u0907\u0938\u0947 \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u0938\u0947\u091f \u0905\u092a \u0915\u0930\u0947\u0902\u0964\n\nk4 = \u092c\u0948\u0915\u0905\u092a\n\nk5 = solstone\n\nk6 = \u0906\u092a\u0915\u093e \u092c\u094d\u0930\u093e\u0909\u091c\u093c\u0930 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932\u093e\u0964\n\nk7 = \u0906\u092a\u0915\u0947 \u092a\u0942\u0930\u093e \u0915\u0930\u0924\u0947 \u0939\u0940 \u092f\u0939 \u0935\u093f\u0902\u0921\u094b \u0906\u0917\u0947 \u092c\u0922\u093c\u0947\u0917\u0940\u0964\n\nk8 = \u092c\u094d\u0930\u093e\u0909\u091c\u093c\u0930 \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0915\u0930\u0947\u0902\n\nk9 = \u0930\u0926\u094d\u0926 \u0915\u0930\u0947\u0902\n\nk10 = \u091a\u0941\u0928\u0947\u0902\n\nk11 = \u092c\u0902\u0926 \u0915\u0930\u0947\u0902\n\nk12 = \u092f\u0939 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0939\u0948\n\nk13 = \u091c\u093e\u0930\u0940 \u0930\u0916\u0947\u0902\n\nk14 = solstone \u0910\u092a \u092e\u0947\u0902 \u091c\u093e\u0930\u0940 \u0930\u0916\u0947\u0902\n\nk15 = \u0915\u0949\u092a\u0940 \u0939\u094b \u0917\u092f\u093e \u2713\n\nk16 = \u0915\u0949\u092a\u0940 \u0939\u094b \u0917\u092f\u093e\n\nk17 = \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902\n\nk18 = \u0915\u0949\u092a\u0940 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u0940\u0964 \u091f\u0947\u0915\u094d\u0938\u094d\u091f \u091a\u0941\u0928\u0947\u0902 \u0914\u0930 \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902\u0964\n\nk19 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0932\u093f\u0902\u0915 \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902\n\nk20 = { $time } \u092e\u0947\u0902 \u0938\u092e\u092f \u0938\u0940\u092e\u093e \u092a\u0942\u0930\u0940 \u0939\u094b\u0917\u0940\n\nk21 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u090f\u0901 \u0914\u0930 \u0935\u0939 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u091c\u0941\u0921\u093c \u091c\u093e\u090f\u0917\u093e\u0964\n\nk22 = \u0905\u092d\u0940 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0928\u0939\u0940\u0902\n\nk23 = \u0906\u092a\u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0932\u094b\u0921 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u0947\n\nk24 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u0947 \u0939\u0948\u0902\u2026\n\nk25 = \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk26 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u0932 \u0928\u0939\u0940\u0902 \u0930\u0939\u093e \u0939\u0948\n\nk27 = \u0926\u0942\u0938\u0930\u093e \u091c\u0930\u094d\u0928\u0932\n\nk28 = \u0921\u093f\u0935\u093e\u0907\u0938\n\nk29 = \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0939\u0941\u0908 \u0921\u093f\u0938\u094d\u0915 \u091c\u0917\u0939\n\nk30 = \u091a\u0932 \u0928\u0939\u0940\u0902 \u0930\u0939\u093e \u0939\u0948\n\nk31 = \u091a\u0932 \u0928\u0939\u0940\u0902 \u0930\u0939\u093e \u0939\u0948\n\nk32 = \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\n\nk33 = \u0936\u0941\u0930\u0942 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk34 = \u092c\u0902\u0926 \u0939\u0948\n\nk35 = \u092c\u0902\u0926 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk36 = Windows \u0915\u0947 \u0932\u093f\u090f solstone \u0910\u092a \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk37 = { $total } \u092e\u0947\u0902 \u0938\u0947 { $done }\n\nk38 = task_installed \u092c\u0942\u0932\u093f\u092f\u0928 \u0939\u094b\u0928\u093e \u091a\u093e\u0939\u093f\u090f\n\nk39 = \u091c\u0930\u094d\u0928\u0932 \u0928\u0947 \u0935\u091c\u0939 \u0928\u0939\u0940\u0902 \u092c\u0924\u093e\u0908\n\nk40 = { \"solstone journal\" } \u0928\u0939\u0940\u0902 \u091a\u0932 \u0938\u0915\u093e: { $error }\n\nk41 = \u091c\u0930\u094d\u0928\u0932 \u0915\u092e\u093e\u0902\u0921 \u091a\u0932\u093e\u092f\u093e \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk42 = \u092f\u0939 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0938\u094d\u0915\u094d\u0930\u0940\u0928 \u092a\u0930 \u0926\u093f\u0916 \u0930\u0939\u093e \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk43 = \u092b\u093c\u094d\u0932\u094b \u0915\u093e \u0905\u091c\u094d\u091e\u093e\u0924 \u0909\u0926\u094d\u0926\u0947\u0936\u094d\u092f { $intent }\n\nk44 = \u0935\u0939 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u0935\u0939\u093e\u0901 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk45 = \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u091a\u0941\u0928\u0928\u0947 \u0915\u0940 \u0935\u093f\u0902\u0921\u094b \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk46 = \u091a\u0941\u0928\u0947\u0902 \u0915\u093f \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0915\u0939\u093e\u0901 \u0930\u0939\u0947\u0917\u093e\n\nk47 = solstone \u0910\u092a \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0939\u0932\u0947 \u0939\u0940 \u0936\u0941\u0930\u0942 \u0939\u094b \u091a\u0941\u0915\u093e \u0939\u0948\u0964 \u0907\u0938\u0947 \u092a\u0942\u0930\u093e \u0915\u0930\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0909\u0938\u0947 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk48 = \u0910\u092a \u0938\u0947\u091f\u0905\u092a \u091b\u094b\u0921\u093c\u093e \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u093e\u0964 \u0938\u0947\u091f\u0905\u092a \u091c\u093e\u0901\u091a\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u092c\u0902\u0926 \u0915\u0930\u0915\u0947 \u092b\u093f\u0930 \u0938\u0947 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk49 = solstone \u0910\u092a \u092e\u0947\u0902 \u0906\u0917\u0947 \u0928\u0939\u0940\u0902 \u092c\u0922\u093c \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk50 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u0924\u0938\u094d\u0935\u0940\u0930 \u092c\u093e\u0907\u091f \u0915\u0947 \u0930\u0942\u092a \u092e\u0947\u0902 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk51 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u092c\u0939\u0941\u0924 \u091c\u093c\u094d\u092f\u093e\u0926\u093e \u0924\u0938\u094d\u0935\u0940\u0930\u0947\u0902 \u0939\u0948\u0902\n\nk52 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u0915\u094b\u0908 \u0924\u0938\u094d\u0935\u0940\u0930 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk53 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u0924\u0938\u094d\u0935\u0940\u0930 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk54 = \u0906\u0907\u0915\u0928 \u0915\u093e \u0906\u0915\u093e\u0930 \u0928\u0939\u0940\u0902 \u0926\u093f\u092f\u093e \u0917\u092f\u093e \u0939\u0948\n\nk55 = { $side } px \u0915\u0940 \u0906\u0907\u0915\u0928 \u0924\u0938\u094d\u0935\u0940\u0930 { $side } px \u0915\u093e PNG \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk56 = \u0906\u0907\u0915\u0928 \u0915\u093e \u0905\u0928\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u0906\u0915\u093e\u0930 { $side }\n\nk57 = \u0935\u0939 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092a\u0924\u093e \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk58 = \u091c\u0930\u094d\u0928\u0932 \u091c\u0935\u093e\u092c \u0928\u0939\u0940\u0902 \u0926\u0947 \u0930\u0939\u093e \u0939\u0948\n\nk59 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0928\u0947 { $status } \u091c\u0935\u093e\u092c \u0926\u093f\u092f\u093e\n\nk60 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u0905\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u091c\u0935\u093e\u092c \u0928\u0939\u0940\u0902 \u092e\u093f\u0932\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk61 = \u092f\u0939 \u0928\u093f\u0936\u093e\u0928 \u0938\u094d\u0915\u094d\u0930\u0940\u0928 \u092a\u0930 \u0926\u093f\u0916 \u0930\u0939\u0947 \u0928\u093f\u0936\u093e\u0928 \u0938\u0947 \u092e\u0947\u0932 \u0928\u0939\u0940\u0902 \u0916\u093e\u0924\u093e\n\nk62 = \u0915\u094b\u0908 \u0914\u0930 \u0915\u093e\u092e \u092a\u0939\u0932\u0947 \u0938\u0947 \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\u0964 \u0907\u0938\u0915\u0947 \u0916\u0924\u094d\u092e \u0939\u094b\u0928\u0947 \u0915\u093e \u0907\u0902\u0924\u091c\u093c\u093e\u0930 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk63 = \u0910\u092a \u0935\u0939 \u092a\u0947\u091c \u0928\u0939\u0940\u0902 \u0916\u094b\u0932\u0924\u093e\n\nk64 = \u0935\u0939 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0932\u093f\u0902\u0915 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk65 = on \u092a\u0948\u0930\u093e\u092e\u0940\u091f\u0930 \u0928\u0939\u0940\u0902 \u092e\u093f\u0932\u093e\n\nk66 = \u0906\u092a\u0915\u0940 \u091c\u0930\u094d\u0928\u0932 \u0938\u0942\u091a\u0940 \u0938\u0939\u0947\u091c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\u0964 \u0910\u092a \u0915\u0940 \u0938\u0947\u091f\u093f\u0902\u0917 \u092b\u093c\u093e\u0907\u0932 \u091c\u093e\u0901\u091a\u0947\u0902 \u0914\u0930 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk67 = \u0930\u0940\u0921\u093e\u092f\u0930\u0947\u0915\u094d\u091f \u0915\u0940 \u0905\u0928\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u092e\u0902\u091c\u093c\u093f\u0932\n\nk68 = \u0905\u091c\u094d\u091e\u093e\u0924 \u0905\u0928\u0941\u0930\u094b\u0927 { $command }\n\nk69 = { $method } { $path } \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u0910\u0938\u093e \u0930\u0942\u091f \u0928\u0939\u0940\u0902 \u0939\u0948 \u091c\u093f\u0938\u0915\u093e \u0910\u092a \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0924\u093e \u0939\u094b\n\nk70 = \u0907\u0938 PC \u092a\u0930 Microsoft Edge WebView2 Runtime \u092e\u094c\u091c\u0942\u0926 \u0928\u0939\u0940\u0902 \u0939\u0948\u0964 Microsoft \u0938\u0947 WebView2 Runtime \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 \u091c\u0930\u094d\u0928\u0932 \u0926\u094b\u092c\u093e\u0930\u093e \u0916\u094b\u0932\u0947\u0902\u0964\n\nk71 = \u0907\u0938 \u092c\u093f\u0932\u094d\u0921 \u092e\u0947\u0902 \u0928\u0947\u091f\u093f\u0935 \u0938\u0947\u091f\u0905\u092a \u0915\u0940 \u0915\u093e\u0930\u094d\u0930\u0935\u093e\u0907\u092f\u093e\u0901 \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\u0902\n\nk72 = \u091c\u0930\u094d\u0928\u0932 \u092c\u0926\u0932\u0928\u0947 \u0938\u0947 \u092a\u0939\u0932\u0947 solstone \u0910\u092a \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0915\u0930\u0947\u0902\u0964\n\nk73 = \u0910\u092a \u0915\u0947 \u0938\u0947\u091f\u0905\u092a \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u091c\u093e\u0901\u091a\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940, \u0907\u0938\u0932\u093f\u090f \u0905\u092d\u0940 \u091c\u0930\u094d\u0928\u0932 \u0928\u0939\u0940\u0902 \u092c\u0926\u0932\u093e \u091c\u093e \u0938\u0915\u0924\u093e\u0964 \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u092c\u0902\u0926 \u0915\u0930\u0915\u0947 \u092b\u093f\u0930 \u0916\u094b\u0932\u0947\u0902\u0964 \u0905\u0917\u0930 \u092f\u0939 \u0932\u0949\u0915 \u092c\u0928\u093e \u0930\u0939\u0947, \u0924\u094b \u0938\u0939\u093e\u092f\u0924\u093e \u091f\u0940\u092e \u0938\u0947 \u0938\u0902\u092a\u0930\u094d\u0915 \u0915\u0930\u0947\u0902\u0964\n\nk74 = \u0938\u0947\u091f\u0905\u092a \u0915\u0949\u092a\u0940 \u0915\u093e JSON \u0905\u092e\u093e\u0928\u094d\u092f \u0939\u0948: { $error }\n\nk75 = \u0907\u0938 \u092c\u093f\u0932\u094d\u0921 \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u0915\u093e \u0915\u094d\u0930\u092e \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk76 = \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e: { $error }\n\nk77 = \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk78 = \u091c\u0930\u094d\u0928\u0932 \u0915\u0947 \u0938\u0947\u091f\u0905\u092a \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u092a\u0922\u093c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\n\nk79 = \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk80 = \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906: { $error }\n\nk81 = Windows { $target } \u0928\u0939\u0940\u0902 \u0916\u094b\u0932 \u0938\u0915\u093e\n\nk82 = \u0935\u0939 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u093e\u0964\n\nk83 = \u0938\u093e\u0907\u0928-\u0907\u0928 \u0938\u0942\u091a\u0940 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u0940 (Windows \u0915\u0940 \u0924\u094d\u0930\u0941\u091f\u093f { $opened })\n\nk84 = \u0938\u093e\u0907\u0928-\u0907\u0928 \u0938\u0942\u091a\u0940 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk85 = \u0938\u093e\u0907\u0928-\u0907\u0928 \u0938\u0942\u091a\u0940 \u0928\u0939\u0940\u0902 \u092c\u0926\u0932\u0940 \u091c\u093e \u0938\u0915\u0940 (Windows \u0915\u0940 \u0924\u094d\u0930\u0941\u091f\u093f { $result })\n\nk86 = \u0938\u093e\u0907\u0928-\u0907\u0928 \u0938\u0942\u091a\u0940 \u092c\u0926\u0932\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk87 = \u091c\u0930\u094d\u0928\u0932 \u0928\u0947 \u0915\u094b\u0908 \u0938\u094d\u0925\u093f\u0924\u093f \u0928\u0939\u0940\u0902 \u092c\u0924\u093e\u0908\n\nk88 = \u0938\u094d\u0925\u093f\u0924\u093f \u0915\u093e \u0905\u0928\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u0938\u094d\u0915\u0940\u092e\u093e { $schema }\n\nk89 = \u092f\u0939 \u091a\u0930\u0923 \u0938\u0939\u0947\u091c\u093e \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk90 = \u091f\u0930\u094d\u092e\u093f\u0928\u0932 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u093e: { $error }\n\nk91 = \u091f\u0930\u094d\u092e\u093f\u0928\u0932 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk92 = \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u093e \u0935\u093f\u0915\u0932\u094d\u092a \u092e\u093e\u0932\u0942\u092e \u0928\u0939\u0940\u0902\n\nk93 = \u0907\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0938\u094d\u0925\u093e\u0928\u0940\u092f \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk94 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0905\u092a\u0928\u0940 \u0935\u093f\u0902\u0921\u094b \u0928\u0939\u0940\u0902 \u0916\u094b\u0932 \u0938\u0915\u093e\u0964{ \"\\u000a\" }{ $reason }\n\nk95 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0905\u092a\u0928\u0940 \u0935\u093f\u0902\u0921\u094b \u0928\u0939\u0940\u0902 \u0916\u094b\u0932 \u0938\u0915\u093e\u0964 \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0930\u0940\u0938\u094d\u091f\u093e\u0930\u094d\u091f \u0915\u0930\u0915\u0947 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk96 = \u0938\u094d\u0925\u093f\u0924\u093f\n\nk97 = \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\n\nk98 = \u092f\u0939 \u0910\u092a \u0907\u0938 PC \u092a\u0930 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u093e\u0932\u0942 \u0930\u0916\u0924\u093e \u0939\u0948\u0964 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u092c\u094d\u0930\u093e\u0909\u091c\u093c\u0930 \u092e\u0947\u0902 \u0916\u0941\u0932\u0924\u093e \u0939\u0948\u0964\n\nk99 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u090f\u0915 \u0928\u091c\u093c\u0930 \u092e\u0947\u0902\n\nk100 = \u091c\u0930\u094d\u0928\u0932 \u092e\u093f\u0932\u093e\n\nk101 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 { $relative } \u0926\u093f\u0916\u093e\n\nk102 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0905\u092d\u0940 \u0926\u093f\u0916\u093e\n\nk103 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0905\u092d\u0940 \u0926\u093f\u0916\u093e \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk104 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 { $relative } \u0926\u093f\u0916\u093e \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk105 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0915\u092c \u0926\u093f\u0916\u093e, \u092a\u0924\u093e \u0928\u0939\u0940\u0902\n\nk106 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0915\u092c \u0926\u093f\u0916\u093e, \u092a\u0924\u093e \u0928\u0939\u0940\u0902 \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk107 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0928\u092f\u093e \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0935\u093e\u0932\u093e \u0932\u093f\u0902\u0915 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk108 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u0902\u0915 \u0915\u0940 \u0938\u092e\u092f \u0938\u0940\u092e\u093e \u092a\u0942\u0930\u0940 \u0939\u094b \u0917\u0908\n\nk109 = \u0938\u094d\u091f\u094b\u0930\u0947\u091c \u0915\u0940 \u091c\u0917\u0939\n\nk110 = \u091c\u0930\u094d\u0928\u0932 \u092c\u0926\u0932\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f, solstone \u0910\u092a \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0915\u0930\u0947\u0902 \u092f\u093e \u0935\u0939 \u091a\u0930\u0923 \u091b\u094b\u0921\u093c\u0947\u0902\u0964 \u092c\u093e\u0926 \u092e\u0947\u0902 \"\u0921\u093f\u0935\u093e\u0907\u0938\" \u092e\u0947\u0902 \u0910\u092a \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0908 \u091c\u093e \u0938\u0915\u0924\u0940 \u0939\u0948\u0964\n\nk111 = \u0910\u092a \u0938\u0947\u091f\u0905\u092a \u091b\u094b\u0921\u093c\u0947\u0902\n\nk112 = \u0938\u0947\u091f\u0905\u092a \u0930\u0941\u0915 \u091c\u093e\u0924\u093e \u0939\u0948\u0964\n\nk113 = \u0935\u0939\u093e\u0901 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092c\u0948\u0915\u0905\u092a \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930\u0928\u0947 \u092a\u0930 \u0928\u092f\u093e \u091c\u0930\u094d\u0928\u0932 \u0935\u0939 \u092c\u0948\u0915\u0905\u092a \u0905\u092a\u0928\u0947 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u092e\u0947\u0902 \u0932\u0947 \u0932\u0947\u0917\u093e\u0964 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092c\u0948\u0915\u0905\u092a \u0924\u092c \u0924\u0915 \u0930\u0941\u0915 \u091c\u093e\u090f\u0917\u093e, \u091c\u092c \u0924\u0915 \u0906\u092a \u0907\u0938\u0947 \u092b\u093f\u0930 \u091a\u093e\u0932\u0942 \u0928\u0939\u0940\u0902 \u0915\u0930\u0924\u0947\u0964\n\nk114 = \u0907\u0938 PC \u092a\u0930 \u0926\u0942\u0938\u0930\u0947 \u091c\u0930\u094d\u0928\u0932\n\nk115 = \u0926\u094b\u0928\u094b\u0902 \u0915\u093e \u0928\u093f\u0936\u093e\u0928 \u090f\u0915 \u0939\u0940 \u0939\u0948, \u0907\u0938\u0932\u093f\u090f \u0906\u092a\u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0909\u0938 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a\u0947\u0902\u0917\u0947 \u091c\u094b \u091a\u0932 \u0930\u0939\u093e \u0939\u094b\u0917\u093e\u0964\n\nk116 = { $path } \u0935\u093e\u0932\u093e \u091c\u0930\u094d\u0928\u0932 \u092d\u0940 sol pbc \u0915\u0947 \u0938\u0902\u091a\u093e\u0932\u0928 \u092e\u0947\u0902 \u091a\u0932 \u0930\u0939\u0947 \u0907\u0938 \u090f\u0928\u094d\u0915\u094d\u0930\u093f\u092a\u094d\u091f\u0947\u0921 \u092c\u0948\u0915\u0905\u092a \u0915\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0924\u093e \u0939\u0948\u0964 \u0926\u094b\u0928\u094b\u0902 \u092e\u0947\u0902 \u0938\u0947 \u090f\u0915 \u0939\u0940 \u0907\u0938\u0915\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930 \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0905\u0917\u0930 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092c\u0948\u0915\u0905\u092a \u0930\u0941\u0915 \u091c\u093e\u090f, \u0924\u094b \u092c\u0948\u0915\u0905\u092a \u092e\u0947\u0902 \u0907\u0938\u0947 \u092b\u093f\u0930 \u091a\u093e\u0932\u0942 \u0915\u0930\u0947\u0902\u0964\n\nk117 = \u0928\u092f\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk118 = { $path } \u092e\u0947\u0902 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u090f\u0917\u093e \u0914\u0930 \u092c\u093f\u0928\u093e \u0915\u093f\u0938\u0940 \u092c\u0926\u0932\u093e\u0935 \u0915\u0947 \u0935\u0939\u0940\u0902 \u0930\u0939\u0947\u0917\u093e\u0964 \u0907\u0938\u0915\u0947 \u092c\u093e\u0926 \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0917\u093e, \u091c\u0939\u093e\u0901 \u0906\u092a \u092c\u0948\u0915\u0905\u092a \u0938\u0947 \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk119 = \u0928\u092f\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902?\n\nk120 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u090f\u0917\u093e \u0914\u0930 \u092c\u093f\u0928\u093e \u0915\u093f\u0938\u0940 \u092c\u0926\u0932\u093e\u0935 \u0915\u0947 \u0905\u092a\u0928\u0947 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u092e\u0947\u0902 \u0930\u0939\u0947\u0917\u093e\u0964 \u0938\u0947\u091f\u0905\u092a \u092e\u0947\u0902 \u0906\u092a \u092c\u0948\u0915\u0905\u092a \u0938\u0947 \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902 \u0914\u0930 \u092f\u0939\u093e\u0901 \u0938\u0947 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u092a\u0930 \u0932\u094c\u091f \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk121 = \u092c\u0926\u0932\u0947\u0902\n\nk122 = { $path } \u092e\u0947\u0902 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u090f\u0917\u093e \u0914\u0930 \u092c\u093f\u0928\u093e \u0915\u093f\u0938\u0940 \u092c\u0926\u0932\u093e\u0935 \u0915\u0947 \u0935\u0939\u0940\u0902 \u0930\u0939\u0947\u0917\u093e\u0964 \u092f\u0939\u093e\u0901 \u0938\u0947 \u0906\u092a \u0909\u0938 \u092a\u0930 \u0932\u094c\u091f \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk123 = { $path } \u0935\u093e\u0932\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0947\u0902?\n\nk124 = \u092f\u0939 \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0947\u0902\n\nk125 = \u0906\u0907\u090f, \u0907\u0938 PC \u092a\u0930 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0928\u093e\u090f\u0901\n\nk126 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u0938\u093e\u092b\u093c \u0915\u0930\u0947\u0902\n\nk127 = \u0906\u092a\u0915\u0940 \u092f\u093e\u0926\u0947\u0902 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u0930\u0939\u0924\u0940 \u0939\u0948\u0902\u0964 \u0939\u0930 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 \u092c\u093f\u0928\u093e PIN \u0915\u0947 \u0916\u0941\u0932\u0947\u0917\u093e\u0964\n\nk128 = PIN \u0938\u093e\u092b\u093c \u0915\u0930\u0947\u0902\n\nk129 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u0938\u093e\u092b\u093c \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk130 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u092c\u0902\u0926 \u0939\u0948\u0964\n\nk131 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u0938\u093e\u092b\u093c \u0915\u0930\u0947\u0902?\n\nk132 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932, \u0938\u0947\u091f\u0905\u092a \u0905\u092d\u0940 \u092c\u093e\u0915\u0940 \u0939\u0948\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = \u0906\u092a\u0915\u093e\u00b7\u091c\u0930\u094d\u0928\u0932\n\nk135 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u0928\u093f\u0936\u093e\u0928, \u0905\u092d\u0940 \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902\n\nk136 = \u0928\u093f\u0936\u093e\u0928\u00b7\u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902\n\nk137 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk138 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0920\u0940\u0915 \u0915\u0930\u0947\u0902 \u092f\u093e \u092b\u093f\u0930 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0902\u0964 \u092b\u093f\u0930 \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0926\u094b\u092c\u093e\u0930\u093e \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\u0964\n\nk139 = \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0915\u0930\u0947\u0902? \u0905\u092d\u0940 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u091c\u093c\u0930\u093f\u090f \u091c\u0941\u0921\u093c\u0947 \u0938\u092d\u0940 \u0921\u093f\u0935\u093e\u0907\u0938 \u0921\u093f\u0938\u094d\u0915\u0928\u0947\u0915\u094d\u091f \u0939\u094b \u091c\u093e\u090f\u0901\u0917\u0947\u0964\n\nk140 = \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u092c\u0902\u0926 \u0915\u0930\u0947\u0902\n\nk141 = \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u092c\u0902\u0926\n\nk142 = \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0905\u092c \u092d\u0940 \u092f\u0939\u0940\u0902 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u0926\u0942\u0938\u0930\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u091c\u093c\u0930\u093f\u090f \u092b\u093c\u094b\u0928 \u092f\u093e \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0909\u0938\u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902\u0964\n\nk143 = \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0905\u092c \u092d\u0940 \u092f\u0939\u0940\u0902 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u0926\u0942\u0938\u0930\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u091c\u093c\u0930\u093f\u090f \u092b\u093c\u094b\u0928 \u092f\u093e \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0909\u0938\u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902\u0964 \u0907\u0938\u0915\u0947 \u092c\u093e\u0926 Windows \u092a\u0942\u091b \u0938\u0915\u0924\u093e \u0939\u0948 \u0915\u093f \u091c\u0930\u094d\u0928\u0932 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930 \u0938\u0915\u0924\u093e \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902\u0964 \u0938\u093e\u092e\u093e\u0928\u094d\u092f \u0916\u093e\u0924\u0947 \u092a\u0930 \u090f\u0921\u092e\u093f\u0928 \u0915\u094b \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947\u0928\u0940 \u0939\u094b\u0917\u0940\u0964\n\nk144 = \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0916\u0941\u0932\u093e \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902, \u092f\u0939 \u0938\u0947\u091f\u093f\u0902\u0917 \u092c\u0926\u0932\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk145 = \u092f\u0939 \u0928\u0939\u0940\u0902 \u091c\u093e\u0901\u091a\u093e \u091c\u093e \u0938\u0915\u093e \u0915\u093f \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902\u0964\n\nk146 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u0947\u0964\n\nk147 = \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e\n\nk148 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964\n\nk149 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964 \u0905\u0917\u0930 Windows \u0928\u0947 \u0928\u0939\u0940\u0902 \u092a\u0942\u091b\u093e \u0914\u0930 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092c \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u092a\u093e \u0930\u0939\u093e, \u0924\u094b Windows \u092e\u0947\u0902 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0915\u094b\u0908 \u092a\u093f\u091b\u0932\u093e \u091a\u0941\u0928\u093e\u0935 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0930\u094b\u0915 \u0930\u0939\u093e \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u090f\u0921\u092e\u093f\u0928 Windows Security \u092e\u0947\u0902 Firewall & network protection \u203a Allow an app through firewall \u092e\u0947\u0902 \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk150 = \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902\n\nk151 = \u0909\u0938\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u092e\u094c\u091c\u0942\u0926 \u0921\u093f\u0935\u093e\u0907\u0938 \u0938\u0940\u0927\u0947 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk152 = \u090f\u0915 \u0939\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u0947 \u0938\u093e\u0925 \u0938\u0940\u0927\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964 \u0905\u0917\u0930 Windows \u0928\u0947 \u0928\u0939\u0940\u0902 \u092a\u0942\u091b\u093e \u0914\u0930 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092c \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u092a\u093e \u0930\u0939\u093e, \u0924\u094b Windows \u092e\u0947\u0902 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0915\u094b\u0908 \u092a\u093f\u091b\u0932\u093e \u091a\u0941\u0928\u093e\u0935 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0930\u094b\u0915 \u0930\u0939\u093e \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u090f\u0921\u092e\u093f\u0928 Windows Security \u092e\u0947\u0902 Firewall & network protection \u203a Allow an app through firewall \u092e\u0947\u0902 \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk153 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u090f\u091c\u0947\u0902\u091f \u0935\u093e\u0932\u0947 \u0939\u093f\u0938\u094d\u0938\u0947 \u092e\u0947\u0902 \u0907\u0938\u0947 \u092c\u0902\u0926 \u0915\u0930\u0928\u0947 \u092a\u0930 \u0909\u0928 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0940 \u092a\u0939\u0941\u0901\u091a \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u0924\u0940 \u0939\u0948\u0964\n\nk154 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u090f\u091c\u0947\u0902\u091f \u0935\u093e\u0932\u0947 \u0939\u093f\u0938\u094d\u0938\u0947 \u092e\u0947\u0902 \u0907\u0938\u0947 \u092c\u0902\u0926 \u0915\u0930\u0928\u0947 \u092a\u0930 \u0909\u0928 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0940 \u092a\u0939\u0941\u0901\u091a \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u0924\u0940 \u0939\u0948\u0964 \u0905\u0917\u0930 Windows \u0928\u0947 \u0928\u0939\u0940\u0902 \u092a\u0942\u091b\u093e \u0914\u0930 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092c \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u092a\u093e \u0930\u0939\u093e, \u0924\u094b Windows \u092e\u0947\u0902 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0915\u094b\u0908 \u092a\u093f\u091b\u0932\u093e \u091a\u0941\u0928\u093e\u0935 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0930\u094b\u0915 \u0930\u0939\u093e \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u090f\u0921\u092e\u093f\u0928 Windows Security \u092e\u0947\u0902 Firewall & network protection \u203a Allow an app through firewall \u092e\u0947\u0902 \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk155 = \u0915\u092d\u0940 \u0915\u0928\u0947\u0915\u094d\u091f \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk156 = \u0915\u092d\u0940 \u0915\u0928\u0947\u0915\u094d\u091f \u0928\u0939\u0940\u0902 \u0939\u0941\u0906 \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk157 = \u092c\u0948\u0915\u0905\u092a \u0916\u094b\u0932\u0947\u0902\n\nk158 = \u0938\u0947\u091f\u0905\u092a \u092a\u0947\u091c \u0916\u094b\u0932\u0947\u0902\n\nk159 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0928\u092f\u093e \u0932\u093f\u0902\u0915 \u0916\u094b\u0932\u0947\u0902\n\nk160 = \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0916\u094b\u0932\u0947\u0902\n\nk161 = try opening the page again\n\nk162 = \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u092a\u0930 \u090f\u0915 \u092c\u093e\u0930 \u092e\u0947\u0902 \u090f\u0915 \u0939\u0940 \u091c\u0930\u094d\u0928\u0932 \u091a\u0932\u0924\u093e \u0939\u0948\u0964 \u092f\u0939\u093e\u0901 \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0916\u093e\u0924\u0947 \u0915\u093e \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\u0964 \u0909\u0938 \u0916\u093e\u0924\u0947 \u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b\u0928\u0947 \u092f\u093e \u0909\u0938 \u0916\u093e\u0924\u0947 \u0938\u0947 \u0932\u0949\u0917 \u0911\u092b\u093c \u0915\u0930\u0928\u0947 \u0915\u0947 \u092c\u093e\u0926 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk163 = \u0907\u0938 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u092a\u0930 \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0916\u093e\u0924\u0947 \u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u090f\u0901\n\nk166 = \u0939\u094b \u0917\u092f\u093e\n\nk167 = \"{ $label }\" \u0905\u092c \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e \u0939\u0948\n\nk168 = \u0905\u092c \u090f\u0915 \u0928\u092f\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e \u0939\u0948\n\nk169 = \u0909\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0926\u0947\u0916\u0947\u0902 \u0915\u093f \u092f\u0939\u0940 \u0928\u093f\u0936\u093e\u0928 \u0926\u093f\u0916 \u0930\u0939\u093e \u0939\u0948, \u092b\u093f\u0930 \u0935\u0939\u0940\u0902 \u091c\u0935\u093e\u092c \u0926\u0947\u0902\u0964 \u0915\u094d\u092f\u093e \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0906\u092a\u0928\u0947 \u0928\u0939\u0940\u0902 \u092c\u0928\u093e\u0908?\n\nk170 = \u0909\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0926\u0947\u0916\u0947\u0902 \u0915\u093f \u092f\u0939\u0940 \u0928\u093f\u0936\u093e\u0928 \u0926\u093f\u0916 \u0930\u0939\u093e \u0939\u0948, \u092b\u093f\u0930 \u0935\u0939\u0940\u0902 \u091c\u0935\u093e\u092c \u0926\u0947\u0902\u0964 \u0935\u0939 \u0915\u0939\u0940\u0902 \u0938\u0947 \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0915\u094d\u092f\u093e \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0906\u092a\u0928\u0947 \u0928\u0939\u0940\u0902 \u092c\u0928\u093e\u0908?\n\nk171 = \u0905\u0917\u0930 solstone \u0910\u092a \u092a\u0942\u091b\u0947, \u0924\u094b \u0926\u0947\u0916\u0947\u0902 \u0915\u093f \u092f\u0939\u0940 \u0928\u093f\u0936\u093e\u0928 \u0926\u093f\u0916 \u0930\u0939\u093e \u0939\u0948, \u092b\u093f\u0930 \u0935\u0939\u0940\u0902 \u091c\u0935\u093e\u092c \u0926\u0947\u0902\u0964 \u0915\u094d\u092f\u093e \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0906\u092a\u0928\u0947 \u0928\u0939\u0940\u0902 \u092c\u0928\u093e\u0908?\n\nk172 = \u0907\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0928\u0939\u0940\u0902 \u0939\u091f \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902 \u092f\u093e \u0907\u0938\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0935\u093e\u0932\u0947 \u0939\u093f\u0938\u094d\u0938\u0947 \u0938\u0947 \u0939\u091f\u093e\u090f\u0901\u0964\n\nk173 = \u091c\u094b\u0921\u093c\u0940 \u0939\u091f \u0917\u0908\u0964 \u092b\u093f\u0930 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0928\u0947 \u0924\u0915 \u092f\u0939 \u0921\u093f\u0935\u093e\u0907\u0938 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e\u0964\n\nk174 = \u0907\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0939\u091f\u093e\u090f\u0901\n\nk175 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u092c\u0902\u0926 \u0939\u0948\u0964 \u0907\u0938\u0932\u093f\u090f \u0915\u094b\u0908 \u0926\u0942\u0938\u0930\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092d\u0940 \u0938\u0940\u0927\u0947 \u0909\u0938 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e\u0964 \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902 \u092f\u093e \u0915\u0939\u0940\u0902 \u0938\u0947 \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0915\u0930\u0947\u0902\u0964 \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0905\u092c \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk176 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0915\u094b\u0921\n\nk177 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092a\u0947\u091c \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u093e\n\nk178 = \u0907\u0938 \u0915\u094b\u0921 \u0915\u094b \u0938\u094d\u0915\u0948\u0928 \u0915\u0930\u0947\u0902 \u092f\u093e \u091c\u093f\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u094b \u091c\u094b\u0921\u093c\u0928\u093e \u0939\u0948, \u0909\u0938 \u092a\u0930 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0932\u093f\u0902\u0915 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk179 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092a\u0947\u091c \u0916\u0941\u0932 \u0930\u0939\u093e \u0939\u0948\u2026\n\nk180 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092f\u0939 \u0932\u093f\u0902\u0915 \u0938\u093f\u0930\u094d\u092b\u093c \u0907\u0938 PC \u0915\u0947 solstone \u0910\u092a \u0915\u0947 \u0932\u093f\u090f \u0915\u093e\u092e \u0915\u0930\u0924\u093e \u0939\u0948\u0964 \u0932\u093f\u0902\u0915 \u0915\u0949\u092a\u0940 \u0939\u094b \u0917\u092f\u093e \u0939\u0948\u0964 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0909\u0938\u0947 solstone \u0910\u092a \u092e\u0947\u0902 \u092a\u0947\u0938\u094d\u091f \u0915\u0930\u0947\u0902\u0964\n\nk181 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092f\u0939 \u0932\u093f\u0902\u0915 \u0938\u093f\u0930\u094d\u092b\u093c \u0907\u0938 PC \u0915\u0947 solstone \u0910\u092a \u0915\u0947 \u0932\u093f\u090f \u0915\u093e\u092e \u0915\u0930\u0924\u093e \u0939\u0948\u0964 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0907\u0938\u0947 \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 solstone \u0910\u092a \u092e\u0947\u0902 \u092a\u0947\u0938\u094d\u091f \u0915\u0930\u0947\u0902\u0964\n\nk182 = \u092c\u0948\u0915\u0905\u092a\n\nk183 = \u0921\u093f\u0935\u093e\u0907\u0938\n\nk184 = \u0939\u094b\u092e\n\nk185 = \u0938\u094d\u091f\u094b\u0930\u0947\u091c \u0915\u0940 \u091c\u0917\u0939\n\nk186 = \u091a\u0932\u0928\u0947 \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f\n\nk187 = \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u093e\n\nk188 = \u0905\u092a\u0921\u0947\u091f\n\nk189 = \u0906\u092a\u0938 \u092e\u0947\u0902 \u091c\u0941\u0921\u093c\u0947 \u091c\u0930\u094d\u0928\u0932\n\nk190 = \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0915\u0930\u0947\u0902\n\nk191 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk192 = \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u0905\u092a\u0928\u093e \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0915\u0930\u0947\u0902 \u2192\n\nk193 = \u0939\u091f\u093e\u090f\u0901\n\nk194 = { $name } \u0915\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0939\u091f \u091c\u093e\u090f\u0917\u0940\u0964 \u092c\u093e\u0926 \u092e\u0947\u0902 \u0906\u092a \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092b\u093f\u0930 \u0938\u0947 \u092c\u0928\u093e \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk195 = \u092f\u0939 \u0921\u093f\u0935\u093e\u0907\u0938 \u0928\u0939\u0940\u0902 \u0939\u091f \u0938\u0915\u093e\n\nk196 = { $name } \u0939\u091f\u093e\u090f\u0901?\n\nk197 = \u092b\u093f\u0930 \u0938\u0947 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk198 = \u091a\u0932\u0928\u0947 \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u2192\n\nk199 = solstone \u0910\u092a\n\nk200 = \u0907\u0938 PC \u092a\u0930 \u091a\u0932\u0924\u093e \u0939\u0948\u0964 \u092e\u093e\u0907\u0915\u094d\u0930\u094b\u092b\u093c\u094b\u0928, \u0938\u094d\u0915\u094d\u0930\u0940\u0928 \u0914\u0930 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u0915\u0940 \u0906\u0935\u093e\u091c\u093c, \u0924\u0940\u0928\u094b\u0902 \u0924\u092c \u0924\u0915 \u092c\u0902\u0926 \u0930\u0939\u0924\u0947 \u0939\u0948\u0902 \u091c\u092c \u0924\u0915 \u0906\u092a \u0909\u0928\u094d\u0939\u0947\u0902 \u091a\u093e\u0932\u0942 \u0928\u0939\u0940\u0902 \u0915\u0930\u0924\u0947\u0964\n\nk201 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932\n\nk202 = \u0907\u0938\u0938\u0947 \u0915\u094d\u092f\u093e \u0938\u0947\u091f \u0905\u092a \u0939\u094b\u0924\u093e \u0939\u0948\n\nk203 = \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092b\u093c\u094b\u0932\u094d\u0921\u0930\n\nk204 = \u092f\u0939 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u0907\u0938 PC \u0915\u0947 \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u091f\u0915\u0930\u093e\u0924\u093e \u0939\u0948\u0964 \u0915\u094b\u0908 \u0926\u0942\u0938\u0930\u093e \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u091a\u0941\u0928\u0947\u0902\u0964\n\nk205 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091c\u094b \u092d\u0940 \u0930\u0916\u0924\u093e \u0939\u0948, \u0935\u0939 \u0907\u0938 PC \u092a\u0930 \u0907\u0938\u0940 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u092e\u0947\u0902 \u0930\u0939\u0924\u093e \u0939\u0948\u0964\n\nk206 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0915\u0939\u093e\u0901 \u0930\u0939\u0924\u093e \u0939\u0948\n\nk207 = { $path } \u0935\u093e\u0932\u0947 \u091c\u0930\u094d\u0928\u0932 \u092a\u0930 \u0935\u093e\u092a\u0938 \u091c\u093e\u090f\u0901\n\nk208 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932\n\nk209 = \u0907\u0938 PC \u092a\u0930 \u0930\u0939\u0924\u093e \u0939\u0948 \u0914\u0930 \u0907\u0938\u092e\u0947\u0902 \u091c\u094b \u092d\u0940 \u091c\u093e\u0924\u093e \u0939\u0948, \u0909\u0938\u0947 \u0938\u0939\u0947\u091c\u0915\u0930 \u0930\u0916\u0924\u093e \u0939\u0948\u0964\n\nk210 = \u092e\u0949\u0921\u0932 \u0915\u0947 \u0905\u0928\u0941\u0930\u094b\u0927 \u0907\u0938 PC \u092a\u0930 \u0939\u0940 \u0930\u0939\u0924\u0947 \u0939\u0948\u0902\u0964 \"\u091c\u093e\u0930\u0940 \u0930\u0916\u0947\u0902\" \u091a\u0941\u0928\u0924\u0947 \u0939\u0940 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0936\u0941\u0930\u0942 \u0939\u094b\u0917\u093e\u0964\n\nk211 = \u0905\u092a\u0928\u093e \u0928\u093e\u092e \u0938\u093e\u092e\u093e\u0928\u094d\u092f \u091f\u0947\u0915\u094d\u0938\u094d\u091f \u092e\u0947\u0902 \u0932\u093f\u0916\u0947\u0902\u0964\n\nk212 = \u092b\u093c\u093e\u0907\u0932 \u092a\u093e\u0925 \u0928\u0939\u0940\u0902, \u0905\u092a\u0928\u093e \u0928\u093e\u092e \u0932\u093f\u0916\u0947\u0902\u0964\n\nk213 = \u0915\u094b\u0908 \u0938\u093e\u092e\u093e\u0928\u094d\u092f \u0932\u0947\u092c\u0932 \u0928\u0939\u0940\u0902, \u092c\u0932\u094d\u0915\u093f \u0935\u0939 \u0928\u093e\u092e \u0932\u093f\u0916\u0947\u0902 \u091c\u093f\u0938\u0938\u0947 \u0932\u094b\u0917 \u0906\u092a\u0915\u094b \u091c\u093e\u0928\u0924\u0947 \u0939\u0948\u0902\u0964 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u0915\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0926\u0942\u0938\u0930\u094b\u0902 \u0938\u0947 \u0906\u092a\u0915\u094b \u0905\u0932\u0917 \u092a\u0939\u091a\u093e\u0928\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0915\u0930\u0924\u093e \u0939\u0948\u0964\n\nk214 = \u0935\u0939 \u0928\u093e\u092e \u0932\u093f\u0916\u0947\u0902 \u091c\u093f\u0938\u0947 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0947\u0964\n\nk215 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u0915\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0938\u093e\u0930 \u0914\u0930 \u092c\u093e\u0924\u091a\u0940\u0924 \u0915\u0947 \u091f\u0947\u0915\u094d\u0938\u094d\u091f \u092e\u0947\u0902, \u0914\u0930 \u092f\u0939 \u092a\u0939\u091a\u093e\u0928\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0915\u0930\u0924\u093e \u0939\u0948 \u0915\u093f \u0915\u094c\u0928-\u0938\u0940 \u0906\u0935\u093e\u091c\u093c \u0906\u092a\u0915\u0940 \u0939\u0948\u0964 \u0907\u0938\u0947 \u0938\u0947\u091f\u093f\u0902\u0917\u094d\u0938 \u092e\u0947\u0902 \u0915\u092d\u0940 \u092d\u0940 \u092c\u0926\u0932\u093e \u091c\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk216 = \u0906\u092a\u0915\u093e \u0928\u093e\u092e\n\nk217 = \u092a\u0939\u0932\u093e \u0928\u093e\u092e, \u092f\u093e \u0906\u092a\u0915\u093e \u092a\u094d\u0930\u091a\u0932\u093f\u0924 \u0928\u093e\u092e\n\nk218 = \u0907\u0938 PC \u092a\u0930\n\nk219 = \u092c\u0948\u0915\u0905\u092a \u0938\u0947 \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930\u0947\u0902\n\nk220 = \u0907\u0938 PC \u092e\u0947\u0902 \u0938\u093e\u0907\u0928 \u0907\u0928 \u0915\u0930\u0928\u0947 \u0915\u0947 \u092c\u093e\u0926 \u0905\u092a\u0928\u0947 \u0906\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0964\n\nk221 = \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk222 = 8 \u092e\u0947\u0902 \u0938\u0947 \u091a\u0930\u0923 { $n }\n\nk223 = \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0939\u094b\u0928\u0947 \u0938\u0947 \u092a\u0939\u0932\u0947 \u0930\u0941\u0915 \u0917\u092f\u093e\u0964\n\nk224 = \u0907\u0938\u092e\u0947\u0902 \u090f\u0915 \u092e\u093f\u0928\u091f \u0932\u0917 \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk225 = \u0906\u092a \u091c\u094b \u092d\u0940 \u091a\u0941\u0928\u0947\u0902, \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938 PC \u092a\u0930 \u0939\u0940 \u0930\u0939\u0947\u0917\u093e\u0964 \u0907\u0938 \u091a\u0941\u0928\u093e\u0935 \u0938\u0947 \u0938\u093f\u0930\u094d\u092b\u093c \u092f\u0939 \u0924\u092f \u0939\u094b\u0924\u093e \u0939\u0948 \u0915\u093f \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u0939\u093e\u0901 \u0939\u094b\u0917\u093e\u0964\n\nk226 = \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923\n\nk227 = \u0907\u0938\u0938\u0947 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0905\u092a\u0928\u0947 \u092a\u093e\u0938 \u0930\u0916\u0940 \u091a\u0940\u091c\u093c\u0947\u0902 \u0938\u092e\u091d\u0928\u0947 \u092e\u0947\u0902 \u092e\u0926\u0926 \u092e\u093f\u0932\u0924\u0940 \u0939\u0948\u0964 \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u0939\u093e\u0901 \u0939\u094b, \u092f\u0939 \u0938\u0947\u091f\u0905\u092a \u092e\u0947\u0902 \u092f\u093e \u092c\u093e\u0926 \u092e\u0947\u0902 \u091a\u0941\u0928 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk228 = \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u0939\u093e\u0901 \u0939\u094b\u0924\u093e \u0939\u0948?\n\nk229 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u0938\u0947\u091f\u0905\u092a \u091c\u093e\u0930\u0940 \u0939\u0948\n\nk230 = File Explorer \u092e\u0947\u0902 \u0926\u093f\u0916\u093e\u090f\u0901\n\nk231 = \u0938\u093e\u0907\u0928 \u0907\u0928 \u092a\u0930 \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } \u092c\u093e\u0907\u091f\n   *[other] { NUMBER($quantity, useGrouping: 0) } \u092c\u093e\u0907\u091f\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk238 = \u0938\u093e\u0907\u0928 \u0907\u0928 \u0915\u0930\u0924\u0947 \u0938\u092e\u092f \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk239 = \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u093e\n\nk240 = \u091c\u0930\u094d\u0928\u0932 \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u092a\u0922\u093c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\n\nk241 = \u092e\u0949\u0921\u0932 \u0915\u093e \u0938\u0947\u091f\u0905\u092a \u091c\u093e\u0930\u0940 \u0939\u0948\n\nk242 = \u0907\u0938 PC \u0915\u0940 \u091c\u093e\u0901\u091a \u091c\u093e\u0930\u0940 \u0939\u0948\n\nk243 = \u092e\u0949\u0921\u0932 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u0947 \u0939\u0948\u0902\n\nk244 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0924\u0948\u092f\u093e\u0930 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk245 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk246 = \u0930\u094b\u0915\u0947\u0902\n\nk247 = journal\n\nk248 = \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\n\nk249 = \u092e\u093e\u0932\u0942\u092e \u0928\u0939\u0940\u0902\n\nk250 = \u092c\u093f\u0928\u093e \u0928\u093e\u092e \u0915\u093e \u0921\u093f\u0935\u093e\u0907\u0938\n\nk251 = \u0905\u092a\u0921\u0947\u091f \u0915\u0940 \u0935\u0939 \u0915\u093e\u0930\u094d\u0930\u0935\u093e\u0908 \u092a\u0942\u0930\u0940 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk252 = \u0905\u092a\u0921\u0947\u091f \u0905\u092a\u0928\u0947 \u0906\u092a \u091c\u093e\u0901\u091a\u0947\u0902\n\nk253 = \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0905\u092a\u0921\u0947\u091f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk254 = \u0905\u092a\u0928\u0947 \u0906\u092a \u0905\u092a\u0921\u0947\u091f\n\nk255 = \u091c\u092c \u092f\u0939 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947\u0917\u093e, \u0924\u092c \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0907\u0938\u0947 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0917\u093e\u0964\n\nk256 = \u0935\u0930\u094d\u0936\u0928 { $target } \u0909\u092a\u0932\u092c\u094d\u0927 \u0939\u0948\n\nk257 = \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0947\u0902\n\nk258 = \u0905\u092d\u0940 \u091c\u093e\u0901\u091a\u0947\u0902\n\nk259 = \u091c\u093e\u0901\u091a \u091c\u093e\u0930\u0940 \u0939\u0948\u2026\n\nk260 = \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u091a\u0941\u0915\u093e \u0939\u0948\u0964 \u0928\u090f \u0935\u0930\u094d\u0936\u0928 \u0915\u0940 \u091c\u093e\u0901\u091a \u091c\u093e\u0930\u0940 \u0939\u0948\u2026\n\nk261 = \u0939\u0930 \u0926\u093f\u0928\n\nk262 = \u0907\u0938 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u0915\u093e \u0921\u0947\u091f\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u092e\u093e\u092a\u093e \u091c\u093e\u0924\u093e \u0939\u0948, \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk263 = \u092f\u0939 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0928\u0939\u0940\u0902 \u0926\u0947\u0924\u093e, \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk264 = \u092f\u0939 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u0930\u094b\u092e\u093f\u0902\u0917 \u092a\u0930 \u0939\u0948, \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk265 = \u0907\u0938 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u092a\u0930 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902, \u092a\u0924\u093e \u0928\u0939\u0940\u0902\u0964 \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk266 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk267 = \u0928\u090f \u0935\u0930\u094d\u0936\u0928 \u0915\u093e \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u092a\u0942\u0930\u093e \u0939\u094b\u0928\u0947 \u0924\u0915 \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0939\u0941\u0906 \u0930\u0939\u0947\u0917\u093e\u0964\n\nk268 = { $target } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk269 = \u091c\u0930\u094d\u0928\u0932 \u091c\u093e\u0901\u091a \u092a\u0942\u0930\u0940 \u0928\u0939\u0940\u0902 \u0915\u0930 \u0938\u0915\u093e\u0964\n\nk270 = \u091c\u0930\u094d\u0928\u0932 \u091c\u093e\u0901\u091a \u092a\u0942\u0930\u0940 \u0928\u0939\u0940\u0902 \u0915\u0930 \u0938\u0915\u093e\u0964 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092d\u0940 \u092f\u0939\u0940\u0902 \u0939\u0948\u0964\n\nk271 = \u091c\u093e\u0901\u091a \u0935\u093f\u092b\u0932 \u0939\u0941\u0908\n\nk272 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\u0964\n\nk273 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\u0964 \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0905\u092c \u092d\u0940 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0939\u0941\u0906 \u0939\u0948\u0964\n\nk274 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0935\u093f\u092b\u0932 \u0939\u0941\u0906\n\nk275 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092d\u0940 \u092f\u0939\u0940\u0902 \u0939\u0948\u0964 \u0905\u0917\u0932\u0940 \u092c\u093e\u0930 \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u0947 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0917\u093e\u0964\n\nk276 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092c \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\u0964 \u0905\u092a\u0921\u0947\u091f \u0915\u0947 \u0932\u093f\u090f \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0947\u0902\u0964\n\nk277 = \u0905\u092a\u0921\u0947\u091f \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk278 = \u0905\u092a\u0921\u0947\u091f \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\u0964 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092d\u0940 \u092f\u0939\u0940\u0902 \u0939\u0948\u0964\n\nk279 = \u0905\u092a\u0921\u0947\u091f \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk280 = journal { $version }\n\nk281 = \u0915\u093f\u0924\u0928\u0940 \u092c\u093e\u0930\n\nk282 = \u0905\u092d\u0940 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0902\n\nk283 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0905\u092a\u0921\u0947\u091f \u0932\u0917\u093e \u0930\u0939\u093e \u0939\u0948\u0964\n\nk284 = { $downloaded } \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk285 = \u0905\u092d\u0940-\u0905\u092d\u0940\n\nk286 = \u0906\u0916\u093f\u0930\u0940 \u091c\u093e\u0901\u091a { $relative }\n\nk287 = \u0939\u0930 \u092e\u0939\u0940\u0928\u0947\n\nk288 = \u0905\u092a\u0921\u0947\u091f \u0915\u0947 \u0932\u093f\u090f \u0915\u092d\u0940 \u091c\u093e\u0901\u091a \u0928\u0939\u0940\u0902 \u0939\u0941\u0908\n\nk289 = \u0905\u092a\u0921\u0947\u091f \u0938\u0947\u091f\u093f\u0902\u0917\u094d\u0938 \u0938\u0939\u0947\u091c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\u0902\u0964 \u0905\u092a\u0928\u0940 \u0910\u092a \u0938\u0947\u091f\u093f\u0902\u0917\u094d\u0938 \u092b\u093c\u093e\u0907\u0932 \u091c\u093e\u0901\u091a\u0947\u0902 \u0914\u0930 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk290 = \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u093e \u0915\u094b\u0908 \u0921\u0947\u091f\u093e \u0928\u0939\u0940\u0902 \u092d\u0947\u091c\u093e \u091c\u093e\u0924\u093e\u0964 \u091c\u093e\u0901\u091a \u0915\u0947 \u0926\u094c\u0930\u093e\u0928 \u0935\u0930\u094d\u0936\u0928 \u0915\u0940 \u0938\u0942\u091a\u0940 \u092e\u0901\u0917\u093e\u0908 \u091c\u093e\u0924\u0940 \u0939\u0948\u0964 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0938\u093f\u0930\u094d\u092b\u093c \u0910\u0938\u0947 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u092a\u0930 \u0939\u094b\u0924\u093e \u0939\u0948 \u091c\u093f\u0938 \u092a\u0930 \u0915\u094b\u0908 \u0930\u094b\u0915 \u0928 \u0939\u094b\u0964\n\nk291 = \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u091a\u0941\u0915\u093e \u0939\u0948\u0964 \u0905\u0917\u0932\u0940 \u092c\u093e\u0930 \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u0947 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0917\u093e\u0964\n\nk292 = \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0947\u0902\n\nk293 = \u092b\u093f\u0930 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk294 = \u092f\u0939 \u092c\u093f\u0932\u094d\u0921 \u0905\u092a\u0928\u0947 \u0906\u092a \u0905\u092a\u0921\u0947\u091f \u0915\u0940 \u091c\u093e\u0901\u091a \u0928\u0939\u0940\u0902 \u0915\u0930 \u0938\u0915\u0924\u093e\u0964\n\nk295 = \u0905\u092a\u0921\u0947\u091f \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\u0902\n\nk296 = \u091c\u0930\u094d\u0928\u0932 \u0938\u092c\u0938\u0947 \u0928\u090f \u0935\u0930\u094d\u0936\u0928 \u092a\u0930 \u0939\u0948\n\nk297 = \u0939\u0930 \u0939\u092b\u093c\u094d\u0924\u0947\n\nk298 = \u0915\u094d\u092f\u093e \u0939\u0941\u0906\n\nk299 = \u0906\u092a\u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\n\n",
"zh-Hans": "k0 = \u914d\u5bf9\u8bbe\u5907\n\nk1 = \u6253\u5f00\u7ec8\u7aef\n\nk2 = \u4ec0\u4e48\u90fd\u6ca1\u6709\u79fb\u52a8\u3002\u4f60\u7684 journal \u4e00\u76f4\u90fd\u5728\u8fd9\u91cc\u3002\n\nk3 = \u5907\u4efd\u53ef\u4fdd\u62a4\u4f60\u7684 journal\u3002\u524d\u5f80\u4f60\u7684 journal \u8bbe\u7f6e\u5907\u4efd\u3002\n\nk4 = \u5907\u4efd\n\nk5 = solstone\n\nk6 = \u4f60\u7684\u6d4f\u89c8\u5668\u6ca1\u6709\u6253\u5f00\u3002\n\nk7 = \u5728\u6d4f\u89c8\u5668\u91cc\u5b8c\u6210\u8bbe\u7f6e\u540e\uff0c\u6b64\u7a97\u53e3\u4f1a\u8fdb\u5165\u4e0b\u4e00\u6b65\u3002\n\nk8 = \u5728\u4f60\u7684\u6d4f\u89c8\u5668\u91cc\u5b8c\u6210\u8bbe\u7f6e\n\nk9 = \u53d6\u6d88\n\nk10 = \u9009\u62e9\n\nk11 = \u5173\u95ed\n\nk12 = \u8fd9\u662f\u4f60\u7684 journal\n\nk13 = \u7ee7\u7eed\n\nk14 = \u5728 solstone \u5e94\u7528\u91cc\u7ee7\u7eed\n\nk15 = \u5df2\u590d\u5236 \u2713\n\nk16 = \u5df2\u590d\u5236\n\nk17 = \u590d\u5236\n\nk18 = \u65e0\u6cd5\u590d\u5236\u3002\u9009\u4e2d\u6587\u672c\u518d\u590d\u5236\u3002\n\nk19 = \u590d\u5236\u914d\u5bf9\u94fe\u63a5\n\nk20 = { $time } \u540e\u8fc7\u671f\n\nk21 = \u914d\u5bf9\u4e00\u53f0\u8bbe\u5907\uff0c\u5b83\u5c31\u4f1a\u52a0\u5165\u4f60\u7684 journal\u3002\n\nk22 = \u8fd8\u6ca1\u6709\u8bbe\u5907\n\nk23 = \u65e0\u6cd5\u52a0\u8f7d\u4f60\u7684\u8bbe\u5907\n\nk24 = \u6b63\u5728\u52a0\u8f7d\u8bbe\u5907\u2026\n\nk25 = \u5148\u542f\u52a8 journal\uff0c\u7136\u540e\u91cd\u8bd5\u3002\n\nk26 = \u4f60\u7684 journal \u6ca1\u6709\u5728\u8fd0\u884c\n\nk27 = \u53e6\u4e00\u4e2a journal\n\nk28 = \u8bbe\u5907\n\nk29 = \u5df2\u7528\u78c1\u76d8\u7a7a\u95f4\n\nk30 = \u672a\u5728\u8fd0\u884c\n\nk31 = \u672a\u5728\u8fd0\u884c\n\nk32 = \u6b63\u5728\u8fd0\u884c\n\nk33 = \u6b63\u5728\u542f\u52a8\u2026\n\nk34 = \u5df2\u505c\u6b62\n\nk35 = \u6b63\u5728\u505c\u6b62\u2026\n\nk36 = \u4e0b\u8f7d\u7528\u4e8e windows \u7684 solstone \u5e94\u7528\n\nk37 = { $done } / { $total }\n\nk38 = task_installed \u5fc5\u987b\u662f\u5e03\u5c14\u503c\n\nk39 = journal \u6ca1\u6709\u8bf4\u660e\u539f\u56e0\n\nk40 = \u65e0\u6cd5\u8fd0\u884c { \"solstone journal\" }\uff1a{ $error }\n\nk41 = \u65e0\u6cd5\u8fd0\u884c journal \u547d\u4ee4\u3002\u91cd\u8bd5\u3002\n\nk42 = \u8fd9\u6b21\u4e0b\u8f7d\u4e0e\u5c4f\u5e55\u4e0a\u663e\u793a\u7684\u4e0d\u4e00\u81f4\u3002\n\nk43 = \u672a\u77e5\u7684\u6d41\u7a0b\u610f\u56fe { $intent }\n\nk44 = \u627e\u4e0d\u5230\u8be5\u6587\u4ef6\u5939\n\nk45 = \u65e0\u6cd5\u6253\u5f00\u6587\u4ef6\u5939\u9009\u62e9\u5668\u3002\u91cd\u8bd5\u3002\n\nk46 = \u9009\u62e9\u4f60\u7684 journal \u6240\u5728\u7684\u4f4d\u7f6e\n\nk47 = \u9996\u6b21\u8bbe\u7f6e\u5df2\u5728 solstone \u5e94\u7528\u4e2d\u5f00\u59cb\u3002\u6253\u5f00\u8be5\u5e94\u7528\u5b8c\u6210\u8bbe\u7f6e\u3002\n\nk48 = \u65e0\u6cd5\u8df3\u8fc7\u5e94\u7528\u8bbe\u7f6e\u3002\u9000\u51fa\u5e76\u91cd\u65b0\u6253\u5f00 journal \u5e94\u7528\uff0c\u67e5\u770b\u9996\u6b21\u8bbe\u7f6e\u3002\n\nk49 = \u65e0\u6cd5\u5728 solstone \u5e94\u7528\u91cc\u7ee7\u7eed\u3002\u518d\u8bd5\u4e00\u6b21\u3002\n\nk50 = \u56fe\u6807\u56fe\u50cf\u4e0d\u662f\u5b57\u8282\n\nk51 = \u56fe\u6807\u56fe\u50cf\u8fc7\u591a\n\nk52 = \u6ca1\u6709\u56fe\u6807\u56fe\u50cf\n\nk53 = \u6ca1\u6709\u56fe\u6807\u56fe\u50cf\n\nk54 = \u6ca1\u6709\u56fe\u6807\u5c3a\u5bf8\n\nk55 = { $side } px \u7684\u56fe\u6807\u56fe\u50cf\u4e0d\u662f { $side } px \u7684 PNG\n\nk56 = \u610f\u5916\u7684\u56fe\u6807\u5c3a\u5bf8 { $side }\n\nk57 = \u8fd9\u4e0d\u662f\u4f60\u7684 journal \u7684\u5730\u5740\n\nk58 = journal \u6ca1\u6709\u5e94\u7b54\n\nk59 = \u4f60\u7684 journal \u5e94\u7b54\u4e86 { $status }\n\nk60 = \u4f60\u7684 journal \u672a\u6309\u9884\u671f\u54cd\u5e94\u3002\u91cd\u8bd5\u3002\n\nk61 = \u8fd9\u4e2a\u6807\u8bb0\u4e0d\u662f\u5c4f\u5e55\u4e0a\u7684\u90a3\u4e2a\n\nk62 = \u53e6\u4e00\u9879\u64cd\u4f5c\u5df2\u5728\u8fd0\u884c\u3002\u7b49\u5b83\u7ed3\u675f\u540e\u518d\u91cd\u8bd5\u3002\n\nk63 = \u8fd9\u4e2a\u9875\u9762\u4e0d\u662f\u6b64\u5e94\u7528\u4f1a\u6253\u5f00\u7684\u9875\u9762\n\nk64 = \u8fd9\u4e0d\u662f\u914d\u5bf9\u94fe\u63a5\n\nk65 = \u7f3a\u5c11 on \u53c2\u6570\n\nk66 = \u65e0\u6cd5\u4fdd\u5b58\u4f60\u7684 journal \u5217\u8868\u3002\u68c0\u67e5\u5e94\u7528\u8bbe\u7f6e\u6587\u4ef6\u540e\u518d\u91cd\u8bd5\u3002\n\nk67 = \u610f\u5916\u7684\u91cd\u5b9a\u5411\u76ee\u7684\u5730\n\nk68 = \u672a\u77e5\u8bf7\u6c42 { $command }\n\nk69 = { $method } { $path } \u4e0d\u662f\u6b64\u5e94\u7528\u4f7f\u7528\u7684 journal \u8def\u7531\n\nk70 = \u8fd9\u53f0 PC \u7f3a\u5c11 Microsoft Edge WebView2 Runtime\u3002\u4ece Microsoft \u5b89\u88c5 WebView2 Runtime\uff0c\u7136\u540e\u91cd\u65b0\u6253\u5f00 journal\u3002\n\nk71 = \u6b64\u6784\u5efa\u4e2d\u7684\u539f\u751f\u9996\u6b21\u8bbe\u7f6e\u64cd\u4f5c\u4e0d\u53ef\u7528\n\nk72 = \u66f4\u6362 journal \u4e4b\u524d\uff0c\u5148\u5728 solstone \u5e94\u7528\u4e2d\u5b8c\u6210\u9996\u6b21\u8bbe\u7f6e\u3002\n\nk73 = \u65e0\u6cd5\u68c0\u67e5\u5e94\u7528\u9996\u6b21\u8bbe\u7f6e\u72b6\u6001\uff0c\u56e0\u6b64\u76ee\u524d\u65e0\u6cd5\u5207\u6362 journal\u3002\u5173\u95ed\u5e76\u91cd\u65b0\u6253\u5f00 journal \u5e94\u7528\u540e\u518d\u68c0\u67e5\u3002\u5982\u679c\u4ecd\u88ab\u9501\u5b9a\uff0c\u8054\u7cfb\u652f\u6301\u3002\n\nk74 = \u9996\u6b21\u8bbe\u7f6e\u6587\u6848\u7684 JSON \u65e0\u6548\uff1a{ $error }\n\nk75 = \u6b64\u6784\u5efa\u4e2d\u7684\u9996\u6b21\u8bbe\u7f6e\u987a\u5e8f\u4e0d\u53ef\u7528\n\nk76 = \u65e0\u6cd5\u5f00\u59cb\u9996\u6b21\u8bbe\u7f6e\uff1a{ $error }\n\nk77 = \u65e0\u6cd5\u542f\u52a8\u9996\u6b21\u8bbe\u7f6e\u3002\u91cd\u8bd5\u3002\n\nk78 = \u65e0\u6cd5\u8bfb\u53d6 journal \u7684\u9996\u6b21\u8bbe\u7f6e\u72b6\u6001\n\nk79 = \u9996\u6b21\u8bbe\u7f6e\u6ca1\u6709\u5b8c\u6210\n\nk80 = \u9996\u6b21\u8bbe\u7f6e\u6ca1\u6709\u5b8c\u6210\uff1a{ $error }\n\nk81 = windows \u65e0\u6cd5\u6253\u5f00 { $target }\n\nk82 = \u65e0\u6cd5\u6253\u5f00\u8be5\u6587\u4ef6\u5939\u3002\n\nk83 = \u65e0\u6cd5\u6253\u5f00\u767b\u5f55\u65f6\u7684\u542f\u52a8\u5217\u8868\uff08windows \u9519\u8bef { $opened }\uff09\n\nk84 = \u65e0\u6cd5\u6253\u5f00\u767b\u5f55\u542f\u52a8\u5217\u8868\u3002\u91cd\u8bd5\u3002\n\nk85 = \u65e0\u6cd5\u66f4\u6539\u767b\u5f55\u65f6\u7684\u542f\u52a8\u5217\u8868\uff08windows \u9519\u8bef { $result }\uff09\n\nk86 = \u65e0\u6cd5\u66f4\u6539\u767b\u5f55\u542f\u52a8\u5217\u8868\u3002\u91cd\u8bd5\u3002\n\nk87 = journal \u6ca1\u6709\u62a5\u544a\u72b6\u6001\n\nk88 = \u610f\u5916\u7684\u72b6\u6001\u6a21\u5f0f { $schema }\n\nk89 = \u65e0\u6cd5\u4fdd\u5b58\u8fd9\u4e00\u6b65\u3002\u518d\u8bd5\u4e00\u6b21\u3002\n\nk90 = \u65e0\u6cd5\u6253\u5f00\u7ec8\u7aef\uff1a{ $error }\n\nk91 = \u65e0\u6cd5\u6253\u5f00\u7ec8\u7aef\u3002\u91cd\u8bd5\u3002\n\nk92 = \u672a\u77e5\u7684\u601d\u8003\u9009\u9879\n\nk93 = \u672c\u5730\u601d\u8003\u5728\u8fd9\u53f0\u8bbe\u5907\u4e0a\u4e0d\u53ef\u7528\n\nk94 = journal \u5e94\u7528\u65e0\u6cd5\u6253\u5f00\u5b83\u7684\u7a97\u53e3\u3002{ \"\\u000a\" }{ $reason }\n\nk95 = journal \u5e94\u7528\u65e0\u6cd5\u6253\u5f00\u7a97\u53e3\u3002\u91cd\u65b0\u542f\u52a8 journal \u5e94\u7528\u540e\u91cd\u8bd5\u3002\n\nk96 = \u72b6\u6001\n\nk97 = \u6b63\u5728\u8fd0\u884c\n\nk98 = \u8fd9\u4e2a\u5e94\u7528\u8ba9\u4f60\u7684 journal \u5728\u8fd9\u53f0 PC \u4e0a\u4fdd\u6301\u8fd0\u884c\u3002\u4f60\u7684 journal \u672c\u8eab\u5728\u4f60\u7684\u6d4f\u89c8\u5668\u91cc\u6253\u5f00\u3002\n\nk99 = \u4f60\u7684 journal\uff0c\u4e00\u76ee\u4e86\u7136\n\nk100 = \u5df2\u627e\u5230 journal\n\nk101 = \u4e0a\u6b21\u51fa\u73b0 { $relative }\n\nk102 = \u4e0a\u6b21\u51fa\u73b0\uff1a\u521a\u521a\n\nk103 = \u4e0a\u6b21\u51fa\u73b0\uff1a\u521a\u521a \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk104 = \u4e0a\u6b21\u51fa\u73b0 { $relative } \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk105 = \u4e0a\u6b21\u51fa\u73b0\u65f6\u95f4\u672a\u77e5\n\nk106 = \u4e0a\u6b21\u51fa\u73b0\u65f6\u95f4\u672a\u77e5 \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk107 = \u6253\u5f00\u65b0\u7684\u914d\u5bf9\u94fe\u63a5\u6765\u914d\u5bf9\u8bbe\u5907\u3002\n\nk108 = \u914d\u5bf9\u94fe\u63a5\u5df2\u8fc7\u671f\n\nk109 = \u5b58\u50a8\u4f4d\u7f6e\n\nk110 = \u8981\u5207\u6362 journal\uff0c\u5148\u5728 solstone \u5e94\u7528\u4e2d\u5b8c\u6210\u9996\u6b21\u8bbe\u7f6e\uff0c\u6216\u8df3\u8fc7\u8be5\u6b65\u9aa4\u3002\u4e4b\u540e\u4f60\u53ef\u4ee5\u5728\u201c\u8bbe\u5907\u201d\u4e2d\u914d\u5bf9\u8be5\u5e94\u7528\u3002\n\nk111 = \u8df3\u8fc7\u5e94\u7528\u8bbe\u7f6e\n\nk112 = \u9996\u6b21\u8bbe\u7f6e\u4f1a\u505c\u6b62\u3002\n\nk113 = \u5982\u679c\u4f60\u5728\u90a3\u91cc\u6062\u590d\u8fd9\u4e2a journal \u7684\u5907\u4efd\uff0c\u65b0\u7684 journal \u4f1a\u63a5\u7ba1\u5b83\uff0c\u800c\u8fd9\u4e2a journal \u4f1a\u505c\u6b62\u5907\u4efd\uff0c\u76f4\u5230\u4f60\u518d\u6b21\u6253\u5f00\u5907\u4efd\u3002\n\nk114 = \u8fd9\u53f0 PC \u4e0a\u7684\u5176\u4ed6 journal\n\nk115 = \u4e24\u8005\u6709\u76f8\u540c\u7684\u6807\u8bb0\uff0c\u6240\u4ee5\u4f60\u7684\u8bbe\u5907\u4f1a\u8fde\u4e0a\u6b63\u5728\u8fd0\u884c\u7684\u90a3\u4e2a\u3002\n\nk116 = { $path } \u91cc\u7684 journal \u4e0e\u8fd9\u4e2a journal \u5171\u7528\u7531 sol pbc \u8fd0\u8425\u7684\u52a0\u5bc6\u5907\u4efd\uff0c\u540c\u4e00\u65f6\u95f4\u53ea\u80fd\u6709\u4e00\u4e2a\u4f7f\u7528\u8fd9\u9879\u5907\u4efd\u3002\u5982\u679c\u8fd9\u4e2a journal \u505c\u6b62\u5907\u4efd\uff0c\u5728\u5907\u4efd\u4e2d\u91cd\u65b0\u6253\u5f00\u5b83\u3002\n\nk117 = \u5f00\u59cb\u65b0\u7684 journal\n\nk118 = \u4f4d\u4e8e { $path } \u7684 journal \u4f1a\u505c\u6b62\u8fd0\u884c\uff0c\u5185\u5bb9\u539f\u6837\u4fdd\u7559\u5728\u539f\u5904\u3002\u63a5\u4e0b\u6765\u5c06\u8fdb\u5165\u9996\u6b21\u8bbe\u7f6e\uff0c\u4f60\u53ef\u4ee5\u4ece\u5907\u4efd\u6062\u590d\u3002\n\nk119 = \u5f00\u59cb\u65b0\u7684 journal\uff1f\n\nk120 = \u4f60\u7684 journal \u4f1a\u505c\u6b62\uff0c\u5e76\u539f\u6837\u7559\u5728\u5b83\u7684\u6587\u4ef6\u5939\u91cc\u3002\u9996\u6b21\u8bbe\u7f6e\u671f\u95f4\u4f60\u53ef\u4ee5\u4ece\u5907\u4efd\u6062\u590d\uff0c\u4e5f\u53ef\u4ee5\u5728\u8fd9\u91cc\u56de\u5230\u8fd9\u4e2a journal\u3002\n\nk121 = \u5207\u6362\n\nk122 = \u4f4d\u4e8e { $path } \u7684 journal \u4f1a\u505c\u6b62\u8fd0\u884c\uff0c\u5185\u5bb9\u539f\u6837\u4fdd\u7559\u5728\u539f\u5904\u3002\u4f60\u53ef\u4ee5\u5728\u8fd9\u91cc\u5207\u6362\u56de\u6765\u3002\n\nk123 = \u5207\u6362\u5230 { $path } \u91cc\u7684 journal\uff1f\n\nk124 = \u5207\u6362\u5230\u8fd9\u4e2a journal\n\nk125 = \u5728\u8fd9\u53f0 PC \u4e0a\u521b\u5efa\u4f60\u7684 journal\n\nk126 = \u6e05\u9664\u4eea\u8868\u76d8 PIN\n\nk127 = \u4f60\u7684\u8bb0\u5fc6\u4f1a\u7559\u5728\u4f60\u7684 journal \u4e2d\u3002\u6bcf\u53f0\u8bbe\u5907\u4e0a\u7684\u4eea\u8868\u76d8\u90fd\u5c06\u76f4\u63a5\u6253\u5f00\uff0c\u65e0\u9700 PIN\u3002\n\nk128 = \u6e05\u9664 PIN\n\nk129 = \u65e0\u6cd5\u6e05\u9664\u4eea\u8868\u76d8 PIN\u3002\u91cd\u8bd5\u3002\n\nk130 = \u4eea\u8868\u76d8 PIN \u5df2\u5173\u95ed\u3002\n\nk131 = \u6e05\u9664\u4eea\u8868\u76d8 PIN\uff1f\n\nk132 = \u4f60\u7684 journal\uff0c\u8fd8\u6ca1\u8bbe\u7f6e\u597d\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = \u4f60\u7684\u00b7journal\n\nk135 = \u4f60\u7684 journal \u6807\u8bb0\u76ee\u524d\u4e0d\u53ef\u7528\n\nk136 = \u6807\u8bb0\u00b7\u4e0d\u53ef\u7528\n\nk137 = \u6b63\u5728\u4e0b\u8f7d\u2026\n\nk138 = \u4fee\u590d\u6216\u91cd\u65b0\u5b89\u88c5 journal \u5e94\u7528\uff0c\u7136\u540e\u91cd\u65b0\u542f\u52a8\u4f60\u7684 journal\u3002\n\nk139 = \u4e0d\u518d\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\u4f60\u7684 journal\uff1f\u73b0\u5728\u7ecf\u7531\u4f60\u7684\u7f51\u7edc\u8fde\u63a5\u7684\u4efb\u4f55\u8bbe\u5907\u90fd\u4f1a\u65ad\u5f00\u3002\n\nk140 = \u505c\u6b62\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk141 = \u4e0d\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk142 = \u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u4ecd\u7136\u53ef\u4ee5\u4ece\u8fd9\u91cc\u914d\u5bf9\uff0c\u4f60\u7684\u4e13\u7528\u7f51\u7edc\u5f00\u542f\u540e\uff0c\u53e6\u4e00\u53f0\u8bbe\u5907\u4e5f\u53ef\u4ee5\u3002\u8981\u901a\u8fc7\u4f60\u81ea\u5df1\u7684\u7f51\u7edc\u914d\u5bf9\u624b\u673a\u6216\u53e6\u4e00\u53f0\u7535\u8111\uff0c\u5c31\u628a\u4f60\u7684 journal \u5bf9\u5b83\u5f00\u653e\u3002\n\nk143 = \u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u4ecd\u7136\u53ef\u4ee5\u4ece\u8fd9\u91cc\u914d\u5bf9\uff0c\u4f60\u7684\u4e13\u7528\u7f51\u7edc\u5f00\u542f\u540e\uff0c\u53e6\u4e00\u53f0\u8bbe\u5907\u4e5f\u53ef\u4ee5\u3002\u8981\u901a\u8fc7\u4f60\u81ea\u5df1\u7684\u7f51\u7edc\u914d\u5bf9\u624b\u673a\u6216\u53e6\u4e00\u53f0\u7535\u8111\uff0c\u5c31\u628a\u4f60\u7684 journal \u5bf9\u5b83\u5f00\u653e\u3002windows \u968f\u540e\u53ef\u80fd\u4f1a\u8be2\u95ee journal \u80fd\u5426\u4f7f\u7528\u7f51\u7edc\uff0c\u5982\u679c\u662f\u6807\u51c6\u8d26\u6237\uff0c\u5c31\u5fc5\u987b\u7531\u7ba1\u7406\u5458\u5141\u8bb8\u5b83\u3002\n\nk144 = \u65e0\u6cd5\u66f4\u6539\u4f60\u7684 journal \u662f\u5426\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\u3002\u91cd\u8bd5\u3002\n\nk145 = \u65e0\u6cd5\u68c0\u67e5\u4f60\u7684 journal \u662f\u5426\u5bf9\u7f51\u7edc\u4e2d\u7684\u8bbe\u5907\u5f00\u653e\u3002\n\nk146 = \u8bbe\u5907\u73b0\u5728\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\u3002\n\nk147 = \u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk148 = \u5728\u201c\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\n\nk149 = \u5728\u201c\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\u5982\u679c windows \u6ca1\u6709\u8be2\u95ee\uff0c\u800c\u8bbe\u5907\u4ecd\u7136\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\uff0cwindows \u91cc\u5148\u524d\u7684\u9009\u62e9\u53ef\u80fd\u6b63\u5728\u963b\u6b62 journal\u3002\u7ba1\u7406\u5458\u53ef\u4ee5\u5728 Windows \u5b89\u5168\u4e2d\u5fc3\u7684\u201c\u9632\u706b\u5899\u548c\u7f51\u7edc\u4fdd\u62a4\u201d \u203a \u201c\u5141\u8bb8\u5e94\u7528\u901a\u8fc7\u9632\u706b\u5899\u201d\u4e2d\u5141\u8bb8\u5b83\u3002\n\nk150 = \u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk151 = \u540c\u4e00\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u53ef\u4ee5\u76f4\u63a5\u4e0e\u4f60\u7684 journal \u914d\u5bf9\u3002\n\nk152 = \u540c\u4e00\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u53ef\u4ee5\u76f4\u63a5\u4e0e\u4f60\u7684 journal \u914d\u5bf9\u3002\u5982\u679c windows \u6ca1\u6709\u8be2\u95ee\uff0c\u800c\u8bbe\u5907\u4ecd\u7136\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\uff0cwindows \u91cc\u5148\u524d\u7684\u9009\u62e9\u53ef\u80fd\u6b63\u5728\u963b\u6b62 journal\u3002\u7ba1\u7406\u5458\u53ef\u4ee5\u5728 Windows \u5b89\u5168\u4e2d\u5fc3\u7684\u201c\u9632\u706b\u5899\u548c\u7f51\u7edc\u4fdd\u62a4\u201d \u203a \u201c\u5141\u8bb8\u5e94\u7528\u901a\u8fc7\u9632\u706b\u5899\u201d\u4e2d\u5141\u8bb8\u5b83\u3002\n\nk153 = \u5728\u201c\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\u4f60\u5728\u81ea\u5df1\u7684 journal \u7684\u201c\u667a\u80fd\u4f53\u201d\u4e2d\u5173\u95ed\u5b83\u4e4b\u540e\uff0c\u4f60\u7684 journal \u5c31\u4e0d\u518d\u5bf9\u8fd9\u4e9b\u8bbe\u5907\u5f00\u653e\u3002\n\nk154 = \u5728\u201c\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\u4f60\u5728\u81ea\u5df1\u7684 journal \u7684\u201c\u667a\u80fd\u4f53\u201d\u4e2d\u5173\u95ed\u5b83\u4e4b\u540e\uff0c\u4f60\u7684 journal \u5c31\u4e0d\u518d\u5bf9\u8fd9\u4e9b\u8bbe\u5907\u5f00\u653e\u3002\u5982\u679c windows \u6ca1\u6709\u8be2\u95ee\uff0c\u800c\u8bbe\u5907\u4ecd\u7136\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\uff0cwindows \u91cc\u5148\u524d\u7684\u9009\u62e9\u53ef\u80fd\u6b63\u5728\u963b\u6b62 journal\u3002\u7ba1\u7406\u5458\u53ef\u4ee5\u5728 Windows \u5b89\u5168\u4e2d\u5fc3\u7684\u201c\u9632\u706b\u5899\u548c\u7f51\u7edc\u4fdd\u62a4\u201d \u203a \u201c\u5141\u8bb8\u5e94\u7528\u901a\u8fc7\u9632\u706b\u5899\u201d\u4e2d\u5141\u8bb8\u5b83\u3002\n\nk155 = \u4ece\u672a\u8fde\u63a5\n\nk156 = \u4ece\u672a\u8fde\u63a5 \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk157 = \u6253\u5f00\u5907\u4efd\n\nk158 = \u6253\u5f00\u9996\u6b21\u8bbe\u7f6e\u9875\u9762\n\nk159 = \u6253\u5f00\u65b0\u7684\u914d\u5bf9\u94fe\u63a5\n\nk160 = \u6253\u5f00\u4f60\u7684 journal\n\nk161 = try opening the page again\n\nk162 = \u4e00\u53f0\u7535\u8111\u4e00\u6b21\u53ea\u80fd\u8fd0\u884c\u4e00\u4e2a journal\uff0c\u8fd9\u91cc\u7684\u53e6\u4e00\u4e2a\u8d26\u6237\u6b63\u5728\u8fd0\u884c\u5b83\u81ea\u5df1\u7684 journal\u3002\u90a3\u4e2a\u8d26\u6237\u505c\u6b62\u5b83\u7684 journal \u6216\u9000\u51fa\u767b\u5f55\u540e\uff0c\u4f60\u7684 journal \u5c31\u53ef\u4ee5\u542f\u52a8\u3002\n\nk163 = \u53e6\u4e00\u4e2a\u8d26\u6237\u7684 journal \u6b63\u5728\u8fd9\u53f0\u7535\u8111\u4e0a\u8fd0\u884c\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \u914d\u5bf9\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\n\nk166 = \u5b8c\u6210\n\nk167 = \u201c{ $label }\u201d\u73b0\u5728\u80fd\u8fde\u4e0a\u4f60\u7684 journal\n\nk168 = \u4e00\u53f0\u65b0\u8bbe\u5907\u73b0\u5728\u80fd\u8fde\u4e0a\u4f60\u7684 journal\n\nk169 = \u786e\u8ba4\u90a3\u53f0\u8bbe\u5907\u663e\u793a\u7684\u662f\u540c\u4e00\u4e2a\u6807\u8bb0\uff0c\u7136\u540e\u5728\u90a3\u53f0\u8bbe\u5907\u4e0a\u56de\u7b54\u3002\u4e0d\u662f\u4f60\u914d\u5bf9\u7684\uff1f\n\nk170 = \u786e\u8ba4\u90a3\u53f0\u8bbe\u5907\u663e\u793a\u7684\u662f\u540c\u4e00\u4e2a\u6807\u8bb0\uff0c\u7136\u540e\u5728\u90a3\u53f0\u8bbe\u5907\u4e0a\u56de\u7b54\u3002\u8fd9\u53f0\u8bbe\u5907\u53ef\u4ee5\u4ece\u4efb\u4f55\u5730\u65b9\u8fde\u4e0a\u4f60\u7684 journal\u3002\u4e0d\u662f\u4f60\u914d\u5bf9\u7684\uff1f\n\nk171 = \u5982\u679c solstone \u5e94\u7528\u63d0\u793a\u786e\u8ba4\uff0c\u5148\u6838\u5bf9\u5e94\u7528\u663e\u793a\u7684\u662f\u540c\u4e00\u4e2a\u6807\u8bb0\uff0c\u518d\u5728\u5e94\u7528\u4e2d\u56de\u7b54\u3002\u4e0d\u662f\u4f60\u914d\u5bf9\u7684\uff1f\n\nk172 = \u65e0\u6cd5\u89e3\u9664\u8fd9\u53f0\u8bbe\u5907\u7684\u914d\u5bf9\u3002\u91cd\u8bd5\uff0c\u6216\u5728\u8bbe\u5907\u91cc\u79fb\u9664\u5b83\u3002\n\nk173 = \u5df2\u89e3\u9664\u914d\u5bf9\u3002\u8fd9\u53f0\u8bbe\u5907\u5728\u518d\u6b21\u914d\u5bf9\u4e4b\u524d\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\u3002\n\nk174 = \u89e3\u9664\u6b64\u8bbe\u5907\u7684\u914d\u5bf9\n\nk175 = \u4f60\u7684 journal \u4e0d\u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\uff0c\u6240\u4ee5\u53e6\u4e00\u53f0\u8bbe\u5907\u8fd8\u4e0d\u80fd\u76f4\u63a5\u8fde\u4e0a\u5b83\u3002\u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\u4f60\u7684 journal\uff0c\u6216\u6253\u5f00\u4f60\u7684\u4e13\u7528\u7f51\u7edc\uff0c\u4ee5\u4fbf\u4ece\u4efb\u4f55\u5730\u65b9\u914d\u5bf9\u3002\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u4ecd\u7136\u53ef\u4ee5\u914d\u5bf9\u3002\n\nk176 = \u914d\u5bf9\u7801\n\nk177 = \u65e0\u6cd5\u6253\u5f00\u914d\u5bf9\n\nk178 = \u626b\u63cf\u8fd9\u4e2a\u7801\uff0c\u6216\u5728\u8981\u6dfb\u52a0\u7684\u8bbe\u5907\u4e0a\u6253\u5f00\u914d\u5bf9\u94fe\u63a5\u3002\n\nk179 = \u6b63\u5728\u6253\u5f00\u914d\u5bf9\u2026\n\nk180 = \u8fd9\u4e2a\u914d\u5bf9\u94fe\u63a5\u4ec5\u9002\u7528\u4e8e\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u3002\u94fe\u63a5\u5df2\u590d\u5236\uff0c\u5c06\u5b83\u7c98\u8d34\u5230 solstone \u5e94\u7528\u4e2d\u5373\u53ef\u914d\u5bf9\u3002\n\nk181 = \u8fd9\u4e2a\u914d\u5bf9\u94fe\u63a5\u4ec5\u9002\u7528\u4e8e\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u3002\u590d\u5236\u94fe\u63a5\uff0c\u7136\u540e\u7c98\u8d34\u5230 solstone \u5e94\u7528\u4e2d\u8fdb\u884c\u914d\u5bf9\u3002\n\nk182 = \u5907\u4efd\n\nk183 = \u8bbe\u5907\n\nk184 = \u4e3b\u9875\n\nk185 = \u5b58\u50a8\u4f4d\u7f6e\n\nk186 = \u8fd0\u884c\u72b6\u6001\n\nk187 = \u542f\u52a8\n\nk188 = \u66f4\u65b0\n\nk189 = \u5bf9\u7aef journal\n\nk190 = \u9000\u51fa journal\n\nk191 = \u6b63\u5728\u505c\u6b62\u4f60\u7684 journal\u2026\n\nk192 = \u5728\u4f60\u7684 journal \u91cc\u6253\u5f00\u4e13\u7528\u7f51\u7edc \u2192\n\nk193 = \u79fb\u9664\n\nk194 = { $name } \u4f1a\u5931\u53bb\u5bf9\u4f60\u7684 journal \u7684\u8bbf\u95ee\u6743\u9650\u3002\u4f60\u4ee5\u540e\u53ef\u4ee5\u518d\u6b21\u914d\u5bf9\u5b83\u3002\n\nk195 = \u65e0\u6cd5\u79fb\u9664\u6b64\u8bbe\u5907\n\nk196 = \u79fb\u9664 { $name }\uff1f\n\nk197 = \u91cd\u542f\n\nk198 = \u8fd0\u884c\u72b6\u6001 \u2192\n\nk199 = solstone \u5e94\u7528\n\nk200 = \u5728\u8fd9\u53f0 PC \u4e0a\u8fd0\u884c\u3002\u9ea6\u514b\u98ce\u3001\u5c4f\u5e55\u548c\u7535\u8111\u58f0\u97f3\u8fd9\u4e09\u4e2a\u6765\u6e90\u4f1a\u5404\u81ea\u4fdd\u6301\u5173\u95ed\uff0c\u76f4\u5230\u4f60\u6253\u5f00\u76f8\u5e94\u7684\u6765\u6e90\u3002\n\nk201 = \u4f60\u7684 journal\n\nk202 = \u8fd9\u6b21\u8981\u8bbe\u7f6e\u7684\u5185\u5bb9\n\nk203 = journal \u6587\u4ef6\u5939\n\nk204 = \u8fd9\u4e2a\u6587\u4ef6\u5939\u4e0e\u8fd9\u53f0 PC \u4e0a\u53e6\u4e00\u4e2a journal \u7684\u6587\u4ef6\u5939\u91cd\u53e0\u3002\u9009\u62e9\u5176\u4ed6\u6587\u4ef6\u5939\u3002\n\nk205 = \u4f60\u7684 journal \u4fdd\u5b58\u7684\u5185\u5bb9\u90fd\u7559\u5728\u8fd9\u53f0 PC \u7684\u8fd9\u4e2a\u6587\u4ef6\u5939\u91cc\u3002\n\nk206 = \u4f60\u7684 journal \u6240\u5728\u7684\u4f4d\u7f6e\n\nk207 = \u56de\u5230 { $path } \u91cc\u7684 journal\n\nk208 = \u4f60\u7684 journal\n\nk209 = \u4f4d\u4e8e\u8fd9\u53f0 PC \u4e0a\uff0c\u4fdd\u5b58\u8fdb\u5165\u5176\u4e2d\u7684\u6240\u6709\u5185\u5bb9\u3002\n\nk210 = \u6a21\u578b\u8bf7\u6c42\u7559\u5728\u8fd9\u53f0 PC \u4e0a\u3002\u7ee7\u7eed\u4f1a\u5f00\u59cb\u4e0b\u8f7d\u3002\n\nk211 = \u4ee5\u7eaf\u6587\u672c\u5f62\u5f0f\u8f93\u5165\u4f60\u7684\u59d3\u540d\u3002\n\nk212 = \u8f93\u5165\u59d3\u540d\uff0c\u800c\u4e0d\u662f\u6587\u4ef6\u8def\u5f84\u3002\n\nk213 = \u8f93\u5165\u4f60\u5e73\u65f6\u4f7f\u7528\u7684\u59d3\u540d\uff0c\u800c\u4e0d\u662f\u901a\u7528\u6807\u7b7e\u3002\u4f60\u7684 journal \u7528\u5b83\u6765\u5c06\u4f60\u4e0e\u4ed6\u4eba\u533a\u5206\u5f00\u3002\n\nk214 = \u8f93\u5165\u4f60\u5e0c\u671b journal \u4f7f\u7528\u7684\u59d3\u540d\u3002\n\nk215 = \u4f60\u7684 journal \u4f1a\u5728\u6458\u8981\u548c\u8f6c\u5199\u4e2d\u4f7f\u7528\u5b83\uff0c\u4e5f\u7528\u5b83\u6765\u5206\u8fa8\u54ea\u4e00\u4e2a\u662f\u4f60\u7684\u58f0\u97f3\u3002\u4f60\u53ef\u4ee5\u968f\u65f6\u5728\u8bbe\u7f6e\u4e2d\u66f4\u6539\u3002\n\nk216 = \u4f60\u7684\u59d3\u540d\n\nk217 = \u540d\u5b57\uff0c\u6216\u5e73\u65f6\u5927\u5bb6\u5bf9\u4f60\u7684\u79f0\u547c\n\nk218 = \u5728\u8fd9\u53f0 PC \u4e0a\n\nk219 = \u4ece\u5907\u4efd\u6062\u590d\n\nk220 = \u4f60\u767b\u5f55\u8fd9\u53f0 PC \u540e\u81ea\u52a8\u542f\u52a8\u3002\n\nk221 = \u5f00\u59cb\u8bbe\u7f6e\n\nk222 = \u7b2c { $n } \u6b65\uff0c\u5171 8 \u6b65\n\nk223 = \u9996\u6b21\u8bbe\u7f6e\u5728\u5b8c\u6210\u524d\u505c\u6b62\u4e86\u3002\n\nk224 = \u8fd9\u53ef\u80fd\u9700\u8981\u4e00\u70b9\u65f6\u95f4\u3002\n\nk225 = \u65e0\u8bba\u4f60\u600e\u4e48\u9009\uff0c\u4f60\u7684 journal \u90fd\u7559\u5728\u8fd9\u53f0 PC \u4e0a\u3002\u8fd9\u4e2a\u9009\u9879\u53ea\u51b3\u5b9a\u5728\u54ea\u91cc\u8fdb\u884c\u601d\u8003\u3002\n\nk226 = \u601d\u8003\n\nk227 = \u5e2e\u52a9\u4f60\u7684 journal \u7406\u89e3\u5b83\u7559\u7740\u7684\u5185\u5bb9\u3002\u4f60\u53ef\u4ee5\u5728\u9996\u6b21\u8bbe\u7f6e\u65f6\u9009\u62e9\u5728\u54ea\u91cc\u8fdb\u884c\u601d\u8003\uff0c\u4e5f\u53ef\u4ee5\u7a0d\u540e\u518d\u9009\u3002\n\nk228 = \u5728\u54ea\u91cc\u8fdb\u884c\u601d\u8003\uff1f\n\nk229 = \u6b63\u5728\u8bbe\u7f6e\u4f60\u7684 journal\n\nk230 = \u5728\u6587\u4ef6\u8d44\u6e90\u7ba1\u7406\u5668\u4e2d\u663e\u793a\n\nk231 = \u767b\u5f55\u65f6\u542f\u52a8\u5931\u8d25\n\nk232 = { $i18nCategory ->\n   *[other] { NUMBER($quantity, useGrouping: 0) } \u5b57\u8282\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \u542f\u52a8\n\nk238 = \u4f60\u767b\u5f55\u65f6\u542f\u52a8 journal\n\nk239 = \u542f\u52a8\n\nk240 = \u65e0\u6cd5\u8bfb\u53d6 journal \u72b6\u6001\n\nk241 = \u6b63\u5728\u8bbe\u7f6e\u6a21\u578b\n\nk242 = \u6b63\u5728\u68c0\u67e5\u8fd9\u53f0 PC\n\nk243 = \u6b63\u5728\u4e0b\u8f7d\u6a21\u578b\n\nk244 = \u6b63\u5728\u51c6\u5907\u4f60\u7684 journal\n\nk245 = \u6b63\u5728\u542f\u52a8\u4f60\u7684 journal\n\nk246 = \u505c\u6b62\n\nk247 = journal\n\nk248 = \u91cd\u8bd5\n\nk249 = \u672a\u77e5\n\nk250 = \u672a\u547d\u540d\u8bbe\u5907\n\nk251 = \u65e0\u6cd5\u5b8c\u6210\u8be5\u66f4\u65b0\u64cd\u4f5c\u3002\u91cd\u8bd5\u3002\n\nk252 = \u81ea\u52a8\u68c0\u67e5\u66f4\u65b0\n\nk253 = \u5728\u540e\u53f0\u4e0b\u8f7d\u66f4\u65b0\n\nk254 = \u81ea\u52a8\u66f4\u65b0\n\nk255 = \u5f53\u6b64\u8fde\u63a5\u5141\u8bb8\u65f6\uff0cjournal \u5e94\u7528\u4f1a\u5728\u540e\u53f0\u4e0b\u8f7d\u5b83\u3002\n\nk256 = \u7248\u672c { $target } \u53ef\u7528\n\nk257 = \u518d\u6b21\u68c0\u67e5\n\nk258 = \u7acb\u5373\u68c0\u67e5\n\nk259 = \u6b63\u5728\u68c0\u67e5\u2026\n\nk260 = \u7248\u672c { $downloaded } \u5df2\u4e0b\u8f7d\u3002\u6b63\u5728\u68c0\u67e5\u662f\u5426\u6709\u66f4\u65b0\u7684\u7248\u672c\u2026\n\nk261 = \u6bcf\u5929\n\nk262 = \u5f53\u524d\u662f\u6309\u6d41\u91cf\u8ba1\u8d39\u7684\u8fde\u63a5\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk263 = \u5f53\u524d\u8fde\u63a5\u4e0d\u5141\u8bb8\u540e\u53f0\u4e0b\u8f7d\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk264 = \u5f53\u524d\u8fde\u63a5\u5904\u4e8e\u6f2b\u6e38\u72b6\u6001\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk265 = \u5c1a\u4e0d\u786e\u5b9a\u5f53\u524d\u8fde\u63a5\u662f\u5426\u5141\u8bb8\u540e\u53f0\u4e0b\u8f7d\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk266 = \u4e0b\u8f7d\n\nk267 = \u5728\u65b0\u7248\u672c\u4e0b\u8f7d\u5b8c\u6210\u4e4b\u524d\uff0c\u5df2\u4e0b\u8f7d\u7684 { $downloaded } \u7248\u672c\u4f1a\u4fdd\u7559\u3002\n\nk268 = \u6b63\u5728\u4e0b\u8f7d { $target }\n\nk269 = journal \u672a\u80fd\u5b8c\u6210\u68c0\u67e5\u3002\n\nk270 = journal \u672a\u80fd\u5b8c\u6210\u68c0\u67e5\u3002\u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u8fd8\u5728\u3002\n\nk271 = \u68c0\u67e5\u5931\u8d25\n\nk272 = \u4e0b\u8f7d\u6ca1\u6709\u5b8c\u6210\u3002\n\nk273 = \u4e0b\u8f7d\u6ca1\u6709\u5b8c\u6210\u3002\u5df2\u4e0b\u8f7d\u7684 { $downloaded } \u7248\u672c\u4ecd\u4f1a\u4fdd\u7559\u3002\n\nk274 = \u4e0b\u8f7d\u5931\u8d25\n\nk275 = \u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u8fd8\u5728\u3002journal \u4f1a\u5728 journal \u5e94\u7528\u4e0b\u6b21\u542f\u52a8\u65f6\u5b89\u88c5\u5b83\u3002\n\nk276 = \u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u4e0d\u518d\u53ef\u7528\u3002\u518d\u6b21\u68c0\u67e5\u66f4\u65b0\u3002\n\nk277 = \u66f4\u65b0\u6ca1\u6709\u5b8c\u6210\n\nk278 = \u66f4\u65b0\u672a\u80fd\u5f00\u59cb\u3002\u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u8fd8\u5728\u3002\n\nk279 = \u66f4\u65b0\u6ca1\u6709\u5f00\u59cb\n\nk280 = journal { $version }\n\nk281 = \u9891\u7387\n\nk282 = \u7acb\u5373\u5b89\u88c5\n\nk283 = journal \u5e94\u7528\u6b63\u5728\u5e94\u7528\u8fd9\u9879\u66f4\u65b0\u3002\n\nk284 = \u6b63\u5728\u5b89\u88c5 { $downloaded }\n\nk285 = \u521a\u521a\n\nk286 = \u4e0a\u6b21\u68c0\u67e5 { $relative }\n\nk287 = \u6bcf\u6708\n\nk288 = \u4ece\u672a\u68c0\u67e5\u8fc7\u66f4\u65b0\n\nk289 = \u65e0\u6cd5\u4fdd\u5b58\u4f60\u7684\u66f4\u65b0\u8bbe\u7f6e\u3002\u68c0\u67e5\u4f60\u7684\u5e94\u7528\u8bbe\u7f6e\u6587\u4ef6\u540e\u91cd\u8bd5\u3002\n\nk290 = \u4e0d\u4f1a\u53d1\u9001\u4f7f\u7528\u6570\u636e\u3002\u68c0\u67e5\u4f1a\u83b7\u53d6\u7248\u672c\u5217\u8868\u3002\u540e\u53f0\u4e0b\u8f7d\u53ea\u5728\u4e0d\u53d7\u9650\u5236\u7684\u8fde\u63a5\u4e0a\u8fd0\u884c\u3002\n\nk291 = \u7248\u672c { $downloaded } \u5df2\u4e0b\u8f7d\u3002journal \u4f1a\u5728 journal \u5e94\u7528\u4e0b\u6b21\u542f\u52a8\u65f6\u5b89\u88c5\u5b83\u3002\n\nk292 = \u91cd\u8bd5\u68c0\u67e5\n\nk293 = \u91cd\u8bd5\u4e0b\u8f7d\n\nk294 = \u6b64\u6784\u5efa\u65e0\u6cd5\u81ea\u884c\u68c0\u67e5\u66f4\u65b0\u3002\n\nk295 = \u66f4\u65b0\u4e0d\u53ef\u7528\n\nk296 = journal \u5df2\u662f\u6700\u65b0\n\nk297 = \u6bcf\u5468\n\nk298 = \u53d1\u751f\u4e86\u4ec0\u4e48\n\nk299 = \u4f60\u7684\u8bbe\u5907\n\n",
"fr": "k0 = associer un appareil\n\nk1 = ouvrir un terminal\n\nk2 = rien n\u2019a boug\u00e9. ton journal a toujours \u00e9t\u00e9 ici.\n\nk3 = la sauvegarde prot\u00e8ge ton journal. configure-la depuis ton journal.\n\nk4 = sauvegarde\n\nk5 = solstone\n\nk6 = ton navigateur ne s\u2019est pas ouvert.\n\nk7 = cette fen\u00eatre passe \u00e0 la suite quand tu as termin\u00e9.\n\nk8 = termine la configuration dans ton navigateur\n\nk9 = annuler\n\nk10 = choisir\n\nk11 = fermer\n\nk12 = c\u2019est ton journal\n\nk13 = continuer\n\nk14 = continuer dans l\u2019app solstone\n\nk15 = copi\u00e9 \u2713\n\nk16 = copi\u00e9\n\nk17 = copier\n\nk18 = impossible de copier. s\u00e9lectionne le texte et copie-le.\n\nk19 = copier le lien d\u2019association\n\nk20 = expire dans { $time }\n\nk21 = associe un appareil pour qu\u2019il rejoigne ton journal.\n\nk22 = aucun appareil pour l\u2019instant\n\nk23 = impossible de charger tes appareils\n\nk24 = chargement des appareils\u2026\n\nk25 = d\u00e9marre le journal, puis r\u00e9essaie.\n\nk26 = ton journal n\u2019est pas en cours d\u2019ex\u00e9cution\n\nk27 = un autre journal\n\nk28 = appareils\n\nk29 = espace disque utilis\u00e9\n\nk30 = \u00e0 l\u2019arr\u00eat\n\nk31 = \u00e0 l\u2019arr\u00eat\n\nk32 = en cours d\u2019ex\u00e9cution\n\nk33 = d\u00e9marrage en cours\u2026\n\nk34 = arr\u00eat\u00e9\n\nk35 = arr\u00eat en cours\u2026\n\nk36 = t\u00e9l\u00e9charger l\u2019app solstone pour windows\n\nk37 = { $done } sur { $total }\n\nk38 = task_installed doit \u00eatre un bool\u00e9en\n\nk39 = le journal n\u2019en a pas donn\u00e9 la raison\n\nk40 = impossible d\u2019ex\u00e9cuter { \"solstone journal\" }\u00a0: { $error }\n\nk41 = impossible d\u2019ex\u00e9cuter la commande journal. r\u00e9essaie.\n\nk42 = ce t\u00e9l\u00e9chargement diff\u00e8re de celui affich\u00e9\n\nk43 = intention du flux inconnue\u00a0: { $intent }\n\nk44 = ce dossier n\u2019existe pas\n\nk45 = impossible d\u2019ouvrir le s\u00e9lecteur de dossiers. r\u00e9essaie.\n\nk46 = choisis o\u00f9 r\u00e9side ton journal\n\nk47 = la configuration a d\u00e9j\u00e0 commenc\u00e9 dans l\u2019app solstone. ouvre-la pour terminer.\n\nk48 = impossible de passer la configuration de l\u2019app. quitte et rouvre l\u2019app journal pour v\u00e9rifier la configuration.\n\nk49 = impossible de continuer dans l\u2019app solstone. r\u00e9essaie.\n\nk50 = l\u2019image d\u2019ic\u00f4ne n\u2019est pas une suite d\u2019octets\n\nk51 = trop d\u2019images d\u2019ic\u00f4nes\n\nk52 = aucune image d\u2019ic\u00f4ne\n\nk53 = aucune image d\u2019ic\u00f4ne\n\nk54 = aucune taille d\u2019ic\u00f4ne\n\nk55 = l\u2019image d\u2019ic\u00f4ne de { $side }\u202fpx n\u2019est pas un PNG de { $side }\u202fpx\n\nk56 = taille d\u2019ic\u00f4ne inattendue\u00a0: { $side }\n\nk57 = ce n\u2019est pas l\u2019adresse de ton journal\n\nk58 = le journal ne r\u00e9pond pas\n\nk59 = ton journal a r\u00e9pondu { $status }\n\nk60 = ton journal n\u2019a pas r\u00e9pondu comme pr\u00e9vu. r\u00e9essaie.\n\nk61 = cette marque diff\u00e8re de celle affich\u00e9e\n\nk62 = une autre action est d\u00e9j\u00e0 en cours. attends qu\u2019elle se termine, puis r\u00e9essaie.\n\nk63 = l\u2019app n\u2019ouvre pas cette page\n\nk64 = ce n\u2019est pas un lien d\u2019association\n\nk65 = param\u00e8tre on manquant\n\nk66 = impossible d\u2019enregistrer la liste de tes journaux. v\u00e9rifie le fichier de param\u00e8tres de l\u2019app et r\u00e9essaie.\n\nk67 = destination de redirection inattendue\n\nk68 = requ\u00eate inconnue\u00a0: { $command }\n\nk69 = { $method } { $path } n\u2019est pas une route du journal utilis\u00e9e par l\u2019app\n\nk70 = le moteur d\u2019ex\u00e9cution Microsoft Edge WebView2 manque sur ce PC. installe le moteur d\u2019ex\u00e9cution WebView2 de Microsoft, puis rouvre journal.\n\nk71 = cette version ne propose pas les actions de configuration natives\n\nk72 = termine la configuration dans l\u2019app solstone avant de changer de journal.\n\nk73 = impossible de v\u00e9rifier l\u2019\u00e9tat de configuration de l\u2019app, tu ne peux donc pas changer de journal pour l\u2019instant. ferme puis rouvre l\u2019app journal pour v\u00e9rifier \u00e0 nouveau. si le blocage persiste, contacte l\u2019assistance.\n\nk74 = JSON invalide du texte de configuration\u00a0: { $error }\n\nk75 = le parcours de configuration initiale est indisponible dans cette version\n\nk76 = impossible de lancer la configuration\u00a0: { $error }\n\nk77 = impossible de d\u00e9marrer la configuration. r\u00e9essaie.\n\nk78 = impossible de lire l\u2019\u00e9tat de configuration du journal\n\nk79 = la configuration ne s\u2019est pas termin\u00e9e\n\nk80 = la configuration ne s\u2019est pas termin\u00e9e\u00a0: { $error }\n\nk81 = windows n\u2019a pas pu ouvrir { $target }\n\nk82 = impossible d\u2019ouvrir ce dossier.\n\nk83 = impossible d\u2019ouvrir la liste d\u2019ouverture de session (erreur windows { $opened })\n\nk84 = impossible d\u2019ouvrir la liste d\u2019ouverture de session. r\u00e9essaie.\n\nk85 = impossible de modifier la liste d\u2019ouverture de session (erreur windows { $result })\n\nk86 = impossible de modifier la liste d\u2019ouverture de session. r\u00e9essaie.\n\nk87 = le journal n\u2019a donn\u00e9 aucun \u00e9tat\n\nk88 = sch\u00e9ma d\u2019\u00e9tat inattendu\u00a0: { $schema }\n\nk89 = impossible d\u2019enregistrer cette \u00e9tape. r\u00e9essaie.\n\nk90 = impossible d\u2019ouvrir un terminal\u00a0: { $error }\n\nk91 = impossible d\u2019ouvrir un terminal. r\u00e9essaie.\n\nk92 = choix de r\u00e9flexion inconnu\n\nk93 = la r\u00e9flexion locale est indisponible sur cet appareil\n\nk94 = l\u2019app journal n\u2019a pas pu ouvrir sa fen\u00eatre.{ \"\\u000a\" }{ $reason }\n\nk95 = l\u2019app journal n\u2019a pas pu ouvrir sa fen\u00eatre. red\u00e9marre l\u2019app journal et r\u00e9essaie.\n\nk96 = \u00e9tat\n\nk97 = en cours d\u2019ex\u00e9cution\n\nk98 = cette app fait tourner ton journal sur ce PC. ton journal lui-m\u00eame s\u2019ouvre dans ton navigateur.\n\nk99 = ton journal en un coup d\u2019\u0153il\n\nk100 = journal trouv\u00e9\n\nk101 = derni\u00e8re activit\u00e9 { $relative }\n\nk102 = derni\u00e8re activit\u00e9 \u00e0 l\u2019instant\n\nk103 = derni\u00e8re activit\u00e9 \u00e0 l\u2019instant \u00b7 association le { $date }\n\nk104 = derni\u00e8re activit\u00e9 { $relative } \u00b7 association le { $date }\n\nk105 = derni\u00e8re activit\u00e9 inconnue\n\nk106 = derni\u00e8re activit\u00e9 inconnue \u00b7 association le { $date }\n\nk107 = ouvre un nouveau lien d\u2019association pour associer un appareil.\n\nk108 = lien d\u2019association expir\u00e9\n\nk109 = emplacement\n\nk110 = pour changer de journal, termine la configuration dans l\u2019app solstone ou passe cette \u00e9tape. tu pourras associer l\u2019app plus tard dans la section appareils.\n\nk111 = passer la configuration de l\u2019app\n\nk112 = la configuration s\u2019arr\u00eate.\n\nk113 = si tu y restaures la sauvegarde de ce journal, le nouveau journal la reprend, et ce journal-ci cesse d\u2019effectuer des sauvegardes jusqu\u2019\u00e0 ce que tu les r\u00e9actives.\n\nk114 = autres journaux sur ce PC\n\nk115 = ils ont la m\u00eame marque. tes appareils joignent celui qui est en cours d\u2019ex\u00e9cution.\n\nk116 = le journal dans { $path } partage cette sauvegarde chiffr\u00e9e exploit\u00e9e par sol pbc. un seul journal peut l\u2019utiliser. si ce journal cesse d\u2019effectuer des sauvegardes, r\u00e9active-les dans la sauvegarde.\n\nk117 = d\u00e9marrer un nouveau journal\n\nk118 = ton journal dans { $path } s\u2019arr\u00eate et reste sur place, sans modification. tu pourras restaurer une sauvegarde dans la configuration qui s\u2019ouvre ensuite.\n\nk119 = d\u00e9marrer un nouveau journal\u202f?\n\nk120 = ton journal s\u2019arr\u00eate et reste dans son dossier, sans modification. pendant la configuration, tu peux restaurer une sauvegarde. tu peux revenir \u00e0 ce journal ici.\n\nk121 = basculer\n\nk122 = ton journal dans { $path } s\u2019arr\u00eate et reste sur place, sans modification. tu peux y revenir ici.\n\nk123 = basculer vers le journal dans { $path }\u202f?\n\nk124 = basculer vers ce journal\n\nk125 = cr\u00e9ons ton journal sur ce PC\n\nk126 = effacer le code PIN du tableau de bord\n\nk127 = tes souvenirs restent dans ton journal. le tableau de bord s\u2019ouvrira sans code PIN sur chaque appareil.\n\nk128 = effacer le code PIN\n\nk129 = impossible d\u2019effacer le code PIN du tableau de bord. r\u00e9essaie.\n\nk130 = le code PIN du tableau de bord est d\u00e9sactiv\u00e9.\n\nk131 = effacer le code PIN du tableau de bord\u202f?\n\nk132 = ton journal, pas encore configur\u00e9\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = ton\u00b7journal\n\nk135 = la marque de ton journal, indisponible pour l\u2019instant\n\nk136 = marque\u00b7indisponible\n\nk137 = t\u00e9l\u00e9chargement en cours\u2026\n\nk138 = r\u00e9pare ou r\u00e9installe l\u2019app journal, puis red\u00e9marre ton journal.\n\nk139 = fermer ton journal aux appareils de ton r\u00e9seau\u202f? tous les appareils actuellement connect\u00e9s via ton r\u00e9seau seront d\u00e9connect\u00e9s.\n\nk140 = fermer aux appareils de ton r\u00e9seau\n\nk141 = ferm\u00e9 aux appareils de ton r\u00e9seau\n\nk142 = l\u2019app solstone sur ce PC peut toujours s\u2019associer depuis ici. un autre appareil pourra aussi s\u2019associer une fois ton r\u00e9seau priv\u00e9 activ\u00e9. pour associer un t\u00e9l\u00e9phone ou un autre ordinateur par ton propre r\u00e9seau, ouvre ton journal \u00e0 ce r\u00e9seau.\n\nk143 = l\u2019app solstone sur ce PC peut toujours s\u2019associer depuis ici. un autre appareil pourra aussi s\u2019associer une fois ton r\u00e9seau priv\u00e9 activ\u00e9. pour associer un t\u00e9l\u00e9phone ou un autre ordinateur par ton propre r\u00e9seau, ouvre ton journal \u00e0 ce r\u00e9seau. windows peut alors te demander si journal peut utiliser le r\u00e9seau. sur un compte standard, cette autorisation doit venir d\u2019un administrateur.\n\nk144 = impossible de modifier l\u2019acc\u00e8s \u00e0 ton journal pour les appareils de ton r\u00e9seau. r\u00e9essaie.\n\nk145 = impossible de v\u00e9rifier si ton journal est ouvert aux appareils sur ton r\u00e9seau.\n\nk146 = les appareils ne peuvent pas joindre ton journal pour l\u2019instant.\n\nk147 = ouvert aux appareils de ton r\u00e9seau\n\nk148 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e.\n\nk149 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e. si windows n\u2019a rien demand\u00e9 et qu\u2019un appareil ne peut toujours pas joindre ton journal, un choix pr\u00e9c\u00e9dent dans windows bloque peut-\u00eatre journal. un administrateur peut l\u2019autoriser dans S\u00e9curit\u00e9 Windows, sous Pare-feu et protection du r\u00e9seau \u203a Autoriser une application via le pare-feu.\n\nk150 = ouvrir aux appareils de ton r\u00e9seau\n\nk151 = les appareils sur le m\u00eame r\u00e9seau peuvent s\u2019associer directement \u00e0 ton journal.\n\nk152 = les appareils sur le m\u00eame r\u00e9seau peuvent s\u2019associer directement \u00e0 ton journal. si windows n\u2019a rien demand\u00e9 et qu\u2019un appareil ne peut toujours pas joindre ton journal, un choix pr\u00e9c\u00e9dent dans windows bloque peut-\u00eatre journal. un administrateur peut l\u2019autoriser dans S\u00e9curit\u00e9 Windows, sous Pare-feu et protection du r\u00e9seau \u203a Autoriser une application via le pare-feu.\n\nk153 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e. il se ferme \u00e0 ces appareils quand tu d\u00e9sactives cette option dans agents, dans ton journal.\n\nk154 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e. il se ferme \u00e0 ces appareils quand tu d\u00e9sactives cette option dans agents, dans ton journal. si windows n\u2019a rien demand\u00e9 et qu\u2019un appareil ne peut toujours pas joindre ton journal, un choix pr\u00e9c\u00e9dent dans windows bloque peut-\u00eatre journal. un administrateur peut l\u2019autoriser dans S\u00e9curit\u00e9 Windows, sous Pare-feu et protection du r\u00e9seau \u203a Autoriser une application via le pare-feu.\n\nk155 = jamais connect\u00e9\n\nk156 = jamais connect\u00e9 \u00b7 association le { $date }\n\nk157 = ouvrir la sauvegarde\n\nk158 = ouvrir la page de configuration\n\nk159 = ouvrir un nouveau lien d\u2019association\n\nk160 = ouvrir ton journal\n\nk161 = try opening the page again\n\nk162 = un seul journal peut tourner \u00e0 la fois sur un ordinateur. ici, un autre compte fait tourner le sien. le tien pourra d\u00e9marrer quand ce compte arr\u00eatera son journal ou fermera sa session.\n\nk163 = le journal d\u2019un autre compte est en cours d\u2019ex\u00e9cution sur cet ordinateur\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = associer l\u2019app solstone sur ce PC\n\nk166 = termin\u00e9\n\nk167 = \"{ $label }\" peut maintenant joindre ton journal\n\nk168 = un nouvel appareil peut maintenant joindre ton journal\n\nk169 = sur cet appareil, v\u00e9rifie qu\u2019il affiche la m\u00eame marque, puis r\u00e9ponds-y. tu ne l\u2019as pas associ\u00e9\u202f?\n\nk170 = sur cet appareil, v\u00e9rifie qu\u2019il affiche la m\u00eame marque, puis r\u00e9ponds-y. il peut joindre ton journal de n\u2019importe o\u00f9. tu ne l\u2019as pas associ\u00e9\u202f?\n\nk171 = si l\u2019app solstone te le demande, v\u00e9rifie qu\u2019elle affiche la m\u00eame marque, puis r\u00e9ponds dans l\u2019app. tu ne l\u2019as pas associ\u00e9e\u202f?\n\nk172 = impossible de dissocier cet appareil. r\u00e9essaie ou retire-le dans la section appareils.\n\nk173 = appareil dissoci\u00e9. il ne peut plus joindre ton journal tant qu\u2019il n\u2019est pas de nouveau associ\u00e9.\n\nk174 = dissocier cet appareil\n\nk175 = ton journal est ferm\u00e9 aux appareils de ton r\u00e9seau. aucun autre appareil ne peut encore le joindre directement. ouvre ton journal aux appareils de ton r\u00e9seau ou active ton r\u00e9seau priv\u00e9 pour associer un appareil de n\u2019importe o\u00f9. l\u2019app solstone sur ce PC peut toujours s\u2019associer.\n\nk176 = code d\u2019association\n\nk177 = impossible d\u2019ouvrir l\u2019association\n\nk178 = scanne ce code ou ouvre le lien d\u2019association sur l\u2019appareil que tu veux ajouter.\n\nk179 = ouverture de l\u2019association en cours\u2026\n\nk180 = ce lien d\u2019association fonctionne uniquement pour l\u2019app solstone sur ce PC. le lien est copi\u00e9. colle-le dans l\u2019app solstone pour l\u2019associer.\n\nk181 = ce lien d\u2019association fonctionne uniquement pour l\u2019app solstone sur ce PC. copie-le, puis colle-le dans l\u2019app solstone pour l\u2019associer.\n\nk182 = sauvegarde\n\nk183 = appareils\n\nk184 = accueil\n\nk185 = emplacement\n\nk186 = \u00e9tat d\u2019ex\u00e9cution\n\nk187 = d\u00e9marrage\n\nk188 = mises \u00e0 jour\n\nk189 = autres journaux\n\nk190 = quitter journal\n\nk191 = arr\u00eat de ton journal en cours\u2026\n\nk192 = active ton r\u00e9seau priv\u00e9 dans ton journal \u2192\n\nk193 = retirer\n\nk194 = { $name } perd l\u2019acc\u00e8s \u00e0 ton journal. tu pourras l\u2019associer de nouveau plus tard.\n\nk195 = impossible de retirer cet appareil\n\nk196 = retirer { $name }\u202f?\n\nk197 = red\u00e9marrer\n\nk198 = \u00e9tat d\u2019ex\u00e9cution \u2192\n\nk199 = l\u2019app solstone\n\nk200 = fonctionne sur ce PC. ton micro, ton \u00e9cran et le son de ton ordinateur restent chacun d\u00e9sactiv\u00e9s jusqu\u2019\u00e0 ce que tu les actives.\n\nk201 = ton journal\n\nk202 = ce que cette configuration met en place\n\nk203 = dossier du journal\n\nk204 = ce dossier chevauche un autre journal sur ce PC. choisis un autre dossier.\n\nk205 = tout ce que garde ton journal reste dans ce dossier sur ce PC.\n\nk206 = o\u00f9 se trouve ton journal\n\nk207 = revenir au journal dans { $path }\n\nk208 = ton journal\n\nk209 = r\u00e9side sur ce PC et garde tout ce qui y entre.\n\nk210 = les requ\u00eates au mod\u00e8le restent sur ce PC. le bouton \"continuer\" lance le t\u00e9l\u00e9chargement.\n\nk211 = saisis ton nom en texte brut.\n\nk212 = saisis un nom, pas un chemin de fichier.\n\nk213 = saisis le nom que tu utilises, pas un libell\u00e9 g\u00e9n\u00e9rique. ton journal s\u2019en sert pour te distinguer des autres personnes.\n\nk214 = saisis le nom que tu veux que ton journal utilise.\n\nk215 = ton journal l\u2019utilise dans les r\u00e9sum\u00e9s et les transcriptions, et pour reconna\u00eetre ta voix. tu peux le modifier \u00e0 tout moment dans les param\u00e8tres.\n\nk216 = ton nom\n\nk217 = pr\u00e9nom, ou comment on t\u2019appelle\n\nk218 = sur ce PC\n\nk219 = restaurer depuis une sauvegarde\n\nk220 = d\u00e9marre automatiquement \u00e0 l\u2019ouverture de ta session sur ce PC.\n\nk221 = commencer la configuration\n\nk222 = \u00e9tape { $n } sur 8\n\nk223 = la configuration s\u2019est arr\u00eat\u00e9e avant la fin.\n\nk224 = \u00e7a peut prendre une minute.\n\nk225 = ton journal reste sur ce PC quel que soit ton choix. tu d\u00e9cides seulement o\u00f9 se fait la r\u00e9flexion.\n\nk226 = r\u00e9flexion\n\nk227 = aide ton journal \u00e0 comprendre ce qu\u2019il garde. tu choisis o\u00f9 elle se fait pendant la configuration ou plus tard.\n\nk228 = o\u00f9 se passe la r\u00e9flexion\u202f?\n\nk229 = configuration de ton journal en cours\n\nk230 = afficher dans l\u2019Explorateur de fichiers\n\nk231 = \u00e9chec\u00a0: lancement \u00e0 l\u2019ouverture de session\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } octet\n    [many] { NUMBER($quantity, useGrouping: 0) } d\u2019octets\n   *[other] { NUMBER($quantity, useGrouping: 0) } octets\n}\n\nk233 = { $value }\u202fGo\n\nk234 = { $value }\u202fko\n\nk235 = { $value }\u202fMo\n\nk236 = { $value }\u202fTo\n\nk237 = d\u00e9marrer\n\nk238 = d\u00e9marrer le journal \u00e0 l\u2019ouverture de ta session\n\nk239 = d\u00e9marrage\n\nk240 = impossible de lire l\u2019\u00e9tat du journal\n\nk241 = configuration du mod\u00e8le en cours\n\nk242 = v\u00e9rification de ce PC en cours\n\nk243 = t\u00e9l\u00e9chargement des mod\u00e8les en cours\n\nk244 = pr\u00e9paration de ton journal en cours\n\nk245 = d\u00e9marrage de ton journal en cours\n\nk246 = arr\u00eater\n\nk247 = journal\n\nk248 = r\u00e9essayer\n\nk249 = inconnu\n\nk250 = appareil sans nom\n\nk251 = impossible d\u2019effectuer cette action de mise \u00e0 jour. r\u00e9essaie.\n\nk252 = v\u00e9rifier les mises \u00e0 jour automatiquement\n\nk253 = t\u00e9l\u00e9charger les mises \u00e0 jour en arri\u00e8re-plan\n\nk254 = mises \u00e0 jour automatiques\n\nk255 = l\u2019app journal la t\u00e9l\u00e9chargera en arri\u00e8re-plan quand cette connexion le permettra.\n\nk256 = la version { $target } est disponible\n\nk257 = v\u00e9rifier de nouveau\n\nk258 = v\u00e9rifier maintenant\n\nk259 = v\u00e9rification en cours\u2026\n\nk260 = la version { $downloaded } a \u00e9t\u00e9 t\u00e9l\u00e9charg\u00e9e. recherche d\u2019une version plus r\u00e9cente\u2026\n\nk261 = tous les jours\n\nk262 = le t\u00e9l\u00e9chargement attend, car cette connexion est limit\u00e9e.\n\nk263 = le t\u00e9l\u00e9chargement attend, car cette connexion ne permet pas de t\u00e9l\u00e9charger en arri\u00e8re-plan.\n\nk264 = le t\u00e9l\u00e9chargement attend, car cette connexion est en itin\u00e9rance.\n\nk265 = le t\u00e9l\u00e9chargement attend, car on ne sait pas si cette connexion permet de t\u00e9l\u00e9charger en arri\u00e8re-plan.\n\nk266 = t\u00e9l\u00e9charger\n\nk267 = la version { $downloaded } reste t\u00e9l\u00e9charg\u00e9e jusqu\u2019\u00e0 la fin du nouveau t\u00e9l\u00e9chargement.\n\nk268 = t\u00e9l\u00e9chargement de { $target } en cours\n\nk269 = le journal n\u2019a pas pu terminer la v\u00e9rification.\n\nk270 = le journal n\u2019a pas pu terminer la v\u00e9rification. la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e est toujours l\u00e0.\n\nk271 = la v\u00e9rification a \u00e9chou\u00e9\n\nk272 = le t\u00e9l\u00e9chargement ne s\u2019est pas termin\u00e9.\n\nk273 = le t\u00e9l\u00e9chargement ne s\u2019est pas termin\u00e9. la version { $downloaded } reste t\u00e9l\u00e9charg\u00e9e.\n\nk274 = le t\u00e9l\u00e9chargement a \u00e9chou\u00e9\n\nk275 = la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e est toujours l\u00e0. le journal l\u2019installera au prochain d\u00e9marrage de l\u2019app journal.\n\nk276 = la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e n\u2019est plus disponible. recherche de nouveau une mise \u00e0 jour.\n\nk277 = la mise \u00e0 jour ne s\u2019est pas termin\u00e9e\n\nk278 = la mise \u00e0 jour n\u2019a pas pu d\u00e9marrer. la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e est toujours l\u00e0.\n\nk279 = la mise \u00e0 jour n\u2019a pas d\u00e9marr\u00e9\n\nk280 = journal { $version }\n\nk281 = fr\u00e9quence\n\nk282 = installer maintenant\n\nk283 = l\u2019app journal applique la mise \u00e0 jour.\n\nk284 = installation de { $downloaded } en cours\n\nk285 = \u00e0 l\u2019instant\n\nk286 = derni\u00e8re v\u00e9rification { $relative }\n\nk287 = chaque mois\n\nk288 = jamais de v\u00e9rification des mises \u00e0 jour\n\nk289 = impossible d\u2019enregistrer tes param\u00e8tres de mise \u00e0 jour. v\u00e9rifie le fichier de param\u00e8tres de l\u2019app et r\u00e9essaie.\n\nk290 = aucune donn\u00e9e d\u2019utilisation n\u2019est envoy\u00e9e. une v\u00e9rification r\u00e9cup\u00e8re la liste des versions. le t\u00e9l\u00e9chargement en arri\u00e8re-plan ne se fait que sur une connexion sans restriction.\n\nk291 = la version { $downloaded } a \u00e9t\u00e9 t\u00e9l\u00e9charg\u00e9e. le journal l\u2019installera au prochain d\u00e9marrage de l\u2019app journal.\n\nk292 = relancer la v\u00e9rification\n\nk293 = relancer le t\u00e9l\u00e9chargement\n\nk294 = cette version ne peut pas rechercher les mises \u00e0 jour toute seule.\n\nk295 = les mises \u00e0 jour sont indisponibles\n\nk296 = le journal est \u00e0 jour\n\nk297 = toutes les semaines\n\nk298 = ce qui s\u2019est pass\u00e9\n\nk299 = tes appareils\n\n",
"pt-BR": "k0 = parear um dispositivo\n\nk1 = abrir um terminal\n\nk2 = nada foi movido. seu di\u00e1rio sempre esteve aqui.\n\nk3 = o backup mant\u00e9m seu di\u00e1rio protegido. configure-o a partir do seu di\u00e1rio.\n\nk4 = backup\n\nk5 = solstone\n\nk6 = seu navegador n\u00e3o abriu.\n\nk7 = esta janela segue adiante quando voc\u00ea terminar.\n\nk8 = termine de configurar no seu navegador\n\nk9 = cancelar\n\nk10 = escolher\n\nk11 = fechar\n\nk12 = este \u00e9 o seu di\u00e1rio\n\nk13 = continuar\n\nk14 = continuar no app solstone\n\nk15 = copiado \u2713\n\nk16 = copiado\n\nk17 = copiar\n\nk18 = n\u00e3o foi poss\u00edvel copiar. selecione o texto e copie-o.\n\nk19 = copiar link de pareamento\n\nk20 = expira em { $time }\n\nk21 = pareie um dispositivo e ele passa a fazer parte do seu di\u00e1rio.\n\nk22 = nenhum dispositivo ainda\n\nk23 = n\u00e3o foi poss\u00edvel carregar seus dispositivos\n\nk24 = carregando dispositivos\u2026\n\nk25 = inicie o di\u00e1rio e depois tente novamente.\n\nk26 = seu di\u00e1rio n\u00e3o est\u00e1 em execu\u00e7\u00e3o\n\nk27 = outro di\u00e1rio\n\nk28 = dispositivos\n\nk29 = espa\u00e7o usado em disco\n\nk30 = n\u00e3o est\u00e1 em execu\u00e7\u00e3o\n\nk31 = n\u00e3o est\u00e1 em execu\u00e7\u00e3o\n\nk32 = em execu\u00e7\u00e3o\n\nk33 = iniciando\u2026\n\nk34 = parado\n\nk35 = parando\u2026\n\nk36 = baixar o app solstone para windows\n\nk37 = { $done } de { $total }\n\nk38 = task_installed precisa ser um booleano\n\nk39 = o di\u00e1rio n\u00e3o disse o motivo\n\nk40 = n\u00e3o foi poss\u00edvel executar { \"solstone journal\" }: { $error }\n\nk41 = n\u00e3o foi poss\u00edvel executar o comando do di\u00e1rio. tente novamente.\n\nk42 = esse download n\u00e3o \u00e9 o que est\u00e1 na tela\n\nk43 = inten\u00e7\u00e3o de fluxo desconhecida { $intent }\n\nk44 = essa pasta n\u00e3o est\u00e1 l\u00e1\n\nk45 = n\u00e3o foi poss\u00edvel abrir o seletor de pastas. tente novamente.\n\nk46 = escolha onde seu di\u00e1rio fica\n\nk47 = a configura\u00e7\u00e3o j\u00e1 come\u00e7ou no app solstone. abra-o para terminar.\n\nk48 = n\u00e3o foi poss\u00edvel pular a configura\u00e7\u00e3o do app. encerre e reabra o app do di\u00e1rio para verificar a configura\u00e7\u00e3o.\n\nk49 = n\u00e3o foi poss\u00edvel continuar no app solstone. tente novamente.\n\nk50 = uma imagem de \u00edcone n\u00e3o est\u00e1 em bytes\n\nk51 = h\u00e1 imagens de \u00edcone demais\n\nk52 = nenhuma imagem de \u00edcone\n\nk53 = sem imagem de \u00edcone\n\nk54 = sem tamanho de \u00edcone\n\nk55 = a imagem de \u00edcone de { $side } px n\u00e3o \u00e9 um PNG de { $side } px\n\nk56 = tamanho de \u00edcone inesperado { $side }\n\nk57 = esse n\u00e3o \u00e9 o endere\u00e7o do seu di\u00e1rio\n\nk58 = o di\u00e1rio n\u00e3o est\u00e1 respondendo\n\nk59 = seu di\u00e1rio respondeu { $status }\n\nk60 = seu di\u00e1rio n\u00e3o respondeu como esperado. tente novamente.\n\nk61 = essa marca n\u00e3o \u00e9 a que est\u00e1 na tela\n\nk62 = outra a\u00e7\u00e3o j\u00e1 est\u00e1 em andamento. espere terminar e tente novamente.\n\nk63 = essa p\u00e1gina n\u00e3o \u00e9 uma das que o app abre\n\nk64 = esse n\u00e3o \u00e9 um link de pareamento\n\nk65 = falta o par\u00e2metro on\n\nk66 = n\u00e3o foi poss\u00edvel salvar sua lista de di\u00e1rios. verifique o arquivo de configura\u00e7\u00f5es do app e tente novamente.\n\nk67 = destino de redirecionamento inesperado\n\nk68 = solicita\u00e7\u00e3o desconhecida { $command }\n\nk69 = { $method } { $path } n\u00e3o \u00e9 uma rota do di\u00e1rio que o app usa\n\nk70 = este PC n\u00e3o tem o Microsoft Edge WebView2 Runtime. instale o WebView2 Runtime da Microsoft e depois abra o journal novamente.\n\nk71 = as a\u00e7\u00f5es nativas de configura\u00e7\u00e3o n\u00e3o est\u00e3o dispon\u00edveis neste build\n\nk72 = termine de configurar no app solstone antes de mudar de di\u00e1rio.\n\nk73 = n\u00e3o foi poss\u00edvel verificar o estado da configura\u00e7\u00e3o do app, ent\u00e3o voc\u00ea n\u00e3o pode mudar de di\u00e1rio agora. feche e reabra o app do di\u00e1rio para verificar novamente. se continuar bloqueado, entre em contato com o suporte.\n\nk74 = JSON do texto de configura\u00e7\u00e3o inv\u00e1lido: { $error }\n\nk75 = a sequ\u00eancia de configura\u00e7\u00e3o n\u00e3o est\u00e1 dispon\u00edvel neste build\n\nk76 = n\u00e3o foi poss\u00edvel iniciar a configura\u00e7\u00e3o: { $error }\n\nk77 = n\u00e3o foi poss\u00edvel iniciar a configura\u00e7\u00e3o. tente novamente.\n\nk78 = n\u00e3o foi poss\u00edvel ler o estado da configura\u00e7\u00e3o do di\u00e1rio\n\nk79 = a configura\u00e7\u00e3o n\u00e3o terminou\n\nk80 = a configura\u00e7\u00e3o n\u00e3o terminou: { $error }\n\nk81 = o windows n\u00e3o conseguiu abrir { $target }\n\nk82 = n\u00e3o foi poss\u00edvel abrir essa pasta.\n\nk83 = n\u00e3o foi poss\u00edvel abrir a lista de abertura ao entrar (erro do windows { $opened })\n\nk84 = n\u00e3o foi poss\u00edvel abrir a lista de abertura ao entrar. tente novamente.\n\nk85 = n\u00e3o foi poss\u00edvel alterar a lista de abertura ao entrar (erro do windows { $result })\n\nk86 = n\u00e3o foi poss\u00edvel alterar a lista de abertura ao entrar. tente novamente.\n\nk87 = o di\u00e1rio n\u00e3o informou nenhum estado\n\nk88 = esquema de estado inesperado { $schema }\n\nk89 = n\u00e3o foi poss\u00edvel salvar esta etapa. tente novamente.\n\nk90 = n\u00e3o foi poss\u00edvel abrir um terminal: { $error }\n\nk91 = n\u00e3o foi poss\u00edvel abrir um terminal. tente novamente.\n\nk92 = escolha de pensamento desconhecida\n\nk93 = o pensamento local n\u00e3o est\u00e1 dispon\u00edvel neste dispositivo\n\nk94 = o app do di\u00e1rio n\u00e3o conseguiu abrir a janela dele.{ \"\\u000a\" }{ $reason }\n\nk95 = o app do di\u00e1rio n\u00e3o conseguiu abrir a janela dele. reinicie o app do di\u00e1rio e tente novamente.\n\nk96 = estado\n\nk97 = em execu\u00e7\u00e3o\n\nk98 = este app mant\u00e9m seu di\u00e1rio em execu\u00e7\u00e3o neste PC. o pr\u00f3prio di\u00e1rio abre no seu navegador.\n\nk99 = seu di\u00e1rio, num relance\n\nk100 = di\u00e1rio encontrado\n\nk101 = visto pela \u00faltima vez { $relative }\n\nk102 = visto pela \u00faltima vez agora h\u00e1 pouco\n\nk103 = visto pela \u00faltima vez agora h\u00e1 pouco \u00b7 pareado em { $date }\n\nk104 = visto pela \u00faltima vez { $relative } \u00b7 pareado em { $date }\n\nk105 = visto pela \u00faltima vez: desconhecido\n\nk106 = visto pela \u00faltima vez: desconhecido \u00b7 pareado em { $date }\n\nk107 = abra um novo link de pareamento para parear um dispositivo.\n\nk108 = link de pareamento expirado\n\nk109 = local\n\nk110 = para mudar de di\u00e1rio, termine a configura\u00e7\u00e3o no app solstone ou pule essa etapa. voc\u00ea pode parear o app depois em dispositivos.\n\nk111 = pular a configura\u00e7\u00e3o do app\n\nk112 = a configura\u00e7\u00e3o inicial \u00e9 interrompida.\n\nk113 = se voc\u00ea restaurar o backup deste di\u00e1rio l\u00e1, o novo di\u00e1rio assume o backup, e este deixa de fazer backup at\u00e9 voc\u00ea ativar o backup novamente.\n\nk114 = outros di\u00e1rios neste PC\n\nk115 = os dois t\u00eam a mesma marca, ent\u00e3o seus dispositivos se conectam ao que estiver em execu\u00e7\u00e3o.\n\nk116 = o di\u00e1rio em { $path } compartilha este backup criptografado operado por sol pbc, e s\u00f3 um pode us\u00e1-lo. se este di\u00e1rio deixar de fazer backup, ative o backup novamente em backup.\n\nk117 = come\u00e7ar um novo di\u00e1rio\n\nk118 = seu di\u00e1rio em { $path } para e continua l\u00e1, sem altera\u00e7\u00f5es. em seguida come\u00e7a a configura\u00e7\u00e3o inicial, onde voc\u00ea pode restaurar de um backup.\n\nk119 = come\u00e7ar um novo di\u00e1rio?\n\nk120 = seu di\u00e1rio para e continua na pasta dele, sem altera\u00e7\u00f5es. durante a configura\u00e7\u00e3o inicial voc\u00ea pode restaurar de um backup, e pode voltar para este di\u00e1rio aqui.\n\nk121 = mudar\n\nk122 = seu di\u00e1rio em { $path } para e continua l\u00e1, sem altera\u00e7\u00f5es. voc\u00ea pode voltar para ele aqui.\n\nk123 = mudar para o di\u00e1rio em { $path }?\n\nk124 = mudar para este di\u00e1rio\n\nk125 = vamos criar seu di\u00e1rio neste PC\n\nk126 = remover o PIN do painel\n\nk127 = suas lembran\u00e7as continuam no seu di\u00e1rio. o painel vai abrir sem PIN em todos os dispositivos.\n\nk128 = remover o PIN\n\nk129 = n\u00e3o foi poss\u00edvel remover o PIN do painel. tente novamente.\n\nk130 = o PIN do painel est\u00e1 desativado.\n\nk131 = remover o PIN do painel?\n\nk132 = o seu di\u00e1rio, ainda n\u00e3o configurado\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = seu\u00b7di\u00e1rio\n\nk135 = a marca do seu di\u00e1rio, indispon\u00edvel agora\n\nk136 = marca\u00b7indispon\u00edvel\n\nk137 = baixando\u2026\n\nk138 = repare ou reinstale o app do di\u00e1rio e depois reinicie seu di\u00e1rio.\n\nk139 = fechar o seu di\u00e1rio para dispositivos na sua rede? qualquer dispositivo conectado pela sua rede agora vai se desconectar.\n\nk140 = fechar para dispositivos na sua rede\n\nk141 = fechado para dispositivos na sua rede\n\nk142 = o app solstone neste PC ainda pode parear por aqui, e outro dispositivo tamb\u00e9m, quando sua rede privada estiver ativada. para parear um celular ou outro computador pela sua pr\u00f3pria rede, abra seu di\u00e1rio para ela.\n\nk143 = o app solstone neste PC ainda pode parear por aqui, e outro dispositivo tamb\u00e9m, quando sua rede privada estiver ativada. para parear um celular ou outro computador pela sua pr\u00f3pria rede, abra seu di\u00e1rio para ela. o windows pode ent\u00e3o perguntar se o journal pode usar a rede e, em uma conta padr\u00e3o, um administrador precisa permitir.\n\nk144 = n\u00e3o foi poss\u00edvel alterar se o seu di\u00e1rio est\u00e1 aberto para dispositivos na sua rede. tente novamente.\n\nk145 = n\u00e3o foi poss\u00edvel verificar se o seu di\u00e1rio est\u00e1 aberto para dispositivos na sua rede.\n\nk146 = os dispositivos n\u00e3o conseguem se conectar ao seu di\u00e1rio agora.\n\nk147 = aberto para dispositivos na sua rede\n\nk148 = o seu di\u00e1rio permanece aberto para dispositivos na sua rede enquanto \"agentes na sua rede\" estiver ativado.\n\nk149 = o seu di\u00e1rio permanece aberto para dispositivos na sua rede enquanto \"agentes na sua rede\" estiver ativado. se o windows n\u00e3o perguntou e um dispositivo ainda n\u00e3o consegue se conectar ao seu di\u00e1rio, uma escolha anterior no windows pode estar bloqueando o journal. um administrador pode permitir isso em Seguran\u00e7a do Windows, em Firewall e prote\u00e7\u00e3o de rede \u203a Permitir um aplicativo pelo firewall.\n\nk150 = abrir para dispositivos na sua rede\n\nk151 = dispositivos na mesma rede podem parear diretamente com o seu di\u00e1rio.\n\nk152 = dispositivos na mesma rede podem parear diretamente com o seu di\u00e1rio. se o windows n\u00e3o perguntou e um dispositivo ainda n\u00e3o consegue se conectar ao seu di\u00e1rio, uma escolha anterior no windows pode estar bloqueando o journal. um administrador pode permitir isso em Seguran\u00e7a do Windows, em Firewall e prote\u00e7\u00e3o de rede \u203a Permitir um aplicativo pelo firewall.\n\nk153 = o seu di\u00e1rio permanece aberto para dispositivos na sua rede enquanto \"agentes na sua rede\" estiver ativado. ele se fecha para eles quando voc\u00ea desativar isso em agentes, no seu di\u00e1rio.\n\nk154 = o seu di\u00e1rio permanece aberto para dispositivos na sua rede enquanto \"agentes na sua rede\" estiver ativado. ele se fecha para eles quando voc\u00ea desativar isso em agentes, no seu di\u00e1rio. se o windows n\u00e3o perguntou e um dispositivo ainda n\u00e3o consegue se conectar ao seu di\u00e1rio, uma escolha anterior no windows pode estar bloqueando o journal. um administrador pode permitir isso em Seguran\u00e7a do Windows, em Firewall e prote\u00e7\u00e3o de rede \u203a Permitir um aplicativo pelo firewall.\n\nk155 = nunca se conectou\n\nk156 = nunca se conectou \u00b7 pareado em { $date }\n\nk157 = abrir backup\n\nk158 = abrir a p\u00e1gina de configura\u00e7\u00e3o\n\nk159 = abrir um novo link de pareamento\n\nk160 = abrir seu di\u00e1rio\n\nk161 = try opening the page again\n\nk162 = s\u00f3 um di\u00e1rio \u00e9 executado por vez em um computador, e outra conta aqui est\u00e1 executando o dela. o seu pode iniciar quando essa conta parar o di\u00e1rio dela ou sair.\n\nk163 = o di\u00e1rio de outra conta est\u00e1 em execu\u00e7\u00e3o neste computador\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = parear o app solstone neste PC\n\nk166 = conclu\u00eddo\n\nk167 = \"{ $label }\" agora pode se conectar ao seu di\u00e1rio\n\nk168 = um novo dispositivo agora pode se conectar ao seu di\u00e1rio\n\nk169 = nesse dispositivo, verifique se ele mostra esta mesma marca e depois responda por l\u00e1. n\u00e3o foi voc\u00ea que pareou?\n\nk170 = nesse dispositivo, verifique se ele mostra esta mesma marca e depois responda por l\u00e1. ele pode se conectar ao seu di\u00e1rio de qualquer lugar. n\u00e3o foi voc\u00ea que pareou?\n\nk171 = se o app solstone perguntar, verifique se ele mostra esta mesma marca e depois responda por l\u00e1. n\u00e3o foi voc\u00ea que pareou?\n\nk172 = n\u00e3o foi poss\u00edvel desparear este dispositivo. tente novamente ou remova-o em dispositivos.\n\nk173 = despareado. o dispositivo n\u00e3o pode se conectar ao seu di\u00e1rio at\u00e9 ser pareado de novo.\n\nk174 = desparear este dispositivo\n\nk175 = seu di\u00e1rio est\u00e1 fechado para dispositivos na sua rede, ent\u00e3o outro dispositivo ainda n\u00e3o consegue se conectar a ele diretamente. abra seu di\u00e1rio para dispositivos na sua rede ou ative sua rede privada para parear de qualquer lugar. o app solstone neste PC ainda pode parear.\n\nk176 = c\u00f3digo de pareamento\n\nk177 = n\u00e3o foi poss\u00edvel abrir o pareamento\n\nk178 = escaneie este c\u00f3digo ou abra o link de pareamento no dispositivo que voc\u00ea quer adicionar.\n\nk179 = abrindo o pareamento\u2026\n\nk180 = este link de pareamento s\u00f3 funciona no app solstone neste PC. ele foi copiado, ent\u00e3o cole-o no app solstone para parear.\n\nk181 = este link de pareamento s\u00f3 funciona no app solstone neste PC. copie-o e depois cole-o no app solstone para parear.\n\nk182 = backup\n\nk183 = dispositivos\n\nk184 = in\u00edcio\n\nk185 = local\n\nk186 = estado de execu\u00e7\u00e3o\n\nk187 = inicializa\u00e7\u00e3o\n\nk188 = atualiza\u00e7\u00f5es\n\nk189 = outros di\u00e1rios\n\nk190 = encerrar o journal\n\nk191 = parando seu di\u00e1rio\u2026\n\nk192 = ativar a rede privada no seu di\u00e1rio \u2192\n\nk193 = remover\n\nk194 = { $name } perde o acesso ao seu di\u00e1rio. voc\u00ea pode parear esse dispositivo de novo depois.\n\nk195 = n\u00e3o foi poss\u00edvel remover este dispositivo\n\nk196 = remover { $name }?\n\nk197 = reiniciar\n\nk198 = estado de execu\u00e7\u00e3o \u2192\n\nk199 = o app solstone\n\nk200 = funciona neste PC. o microfone, a tela e o som do computador ficam desativados at\u00e9 voc\u00ea ativar cada um.\n\nk201 = seu di\u00e1rio\n\nk202 = o que isto configura\n\nk203 = pasta do di\u00e1rio\n\nk204 = esta pasta se sobrep\u00f5e a outro di\u00e1rio neste PC. escolha outra pasta.\n\nk205 = tudo o que seu di\u00e1rio guarda fica nesta pasta, neste PC.\n\nk206 = onde seu di\u00e1rio fica\n\nk207 = voltar ao di\u00e1rio em { $path }\n\nk208 = seu di\u00e1rio\n\nk209 = fica neste PC e guarda tudo o que entra nele.\n\nk210 = as solicita\u00e7\u00f5es ao modelo ficam neste PC. continuar inicia o download.\n\nk211 = digite seu nome como texto simples.\n\nk212 = digite um nome, n\u00e3o um caminho de arquivo.\n\nk213 = digite um nome que voc\u00ea usa, n\u00e3o um r\u00f3tulo gen\u00e9rico. seu di\u00e1rio usa esse nome para distinguir voc\u00ea das outras pessoas.\n\nk214 = digite o nome que voc\u00ea quer que seu di\u00e1rio use.\n\nk215 = seu di\u00e1rio usa esse nome nos resumos e nas transcri\u00e7\u00f5es, e para saber qual voz \u00e9 a sua. voc\u00ea pode alterar quando quiser nas configura\u00e7\u00f5es.\n\nk216 = seu nome\n\nk217 = primeiro nome, ou como chamam voc\u00ea\n\nk218 = neste PC\n\nk219 = restaurar de um backup\n\nk220 = iniciar automaticamente depois que voc\u00ea entrar neste PC.\n\nk221 = iniciar a configura\u00e7\u00e3o\n\nk222 = etapa { $n } de 8\n\nk223 = a configura\u00e7\u00e3o parou antes de terminar.\n\nk224 = isso pode levar um minuto.\n\nk225 = seu di\u00e1rio fica neste PC, seja qual for a sua escolha. isto s\u00f3 decide onde o pensamento acontece.\n\nk226 = pensamento\n\nk227 = ajuda seu di\u00e1rio a dar sentido ao que guarda. voc\u00ea escolhe onde durante a configura\u00e7\u00e3o ou depois.\n\nk228 = onde o pensamento acontece?\n\nk229 = configurando seu di\u00e1rio\n\nk230 = mostrar no Explorador de Arquivos\n\nk231 = falha na abertura ao entrar\n\nk232 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n    [many] { NUMBER($quantity, useGrouping: 0) } de bytes\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = iniciar\n\nk238 = iniciar o di\u00e1rio quando voc\u00ea entrar\n\nk239 = inicializa\u00e7\u00e3o\n\nk240 = n\u00e3o foi poss\u00edvel ler o estado do di\u00e1rio\n\nk241 = configurando o modelo\n\nk242 = verificando este PC\n\nk243 = baixando modelos\n\nk244 = preparando seu di\u00e1rio\n\nk245 = iniciando seu di\u00e1rio\n\nk246 = parar\n\nk247 = journal\n\nk248 = tentar novamente\n\nk249 = desconhecido\n\nk250 = dispositivo sem nome\n\nk251 = n\u00e3o foi poss\u00edvel concluir essa a\u00e7\u00e3o de atualiza\u00e7\u00e3o. tente novamente.\n\nk252 = buscar atualiza\u00e7\u00f5es automaticamente\n\nk253 = baixar atualiza\u00e7\u00f5es em segundo plano\n\nk254 = atualiza\u00e7\u00f5es autom\u00e1ticas\n\nk255 = o app do di\u00e1rio vai baix\u00e1-la em segundo plano quando esta conex\u00e3o permitir.\n\nk256 = a vers\u00e3o { $target } est\u00e1 dispon\u00edvel\n\nk257 = verificar de novo\n\nk258 = verificar agora\n\nk259 = verificando\u2026\n\nk260 = a vers\u00e3o { $downloaded } foi baixada. verificando se h\u00e1 uma mais nova\u2026\n\nk261 = todo dia\n\nk262 = esta \u00e9 uma conex\u00e3o limitada, ent\u00e3o o download est\u00e1 aguardando.\n\nk263 = esta conex\u00e3o n\u00e3o permite download em segundo plano, ent\u00e3o ele est\u00e1 aguardando.\n\nk264 = esta conex\u00e3o est\u00e1 em roaming, ent\u00e3o o download est\u00e1 aguardando.\n\nk265 = n\u00e3o se sabe se a conex\u00e3o permite download em segundo plano, ent\u00e3o ele est\u00e1 aguardando.\n\nk266 = baixar\n\nk267 = a vers\u00e3o { $downloaded } continua baixada at\u00e9 a nova terminar.\n\nk268 = baixando { $target }\n\nk269 = o di\u00e1rio n\u00e3o conseguiu concluir a verifica\u00e7\u00e3o.\n\nk270 = o di\u00e1rio n\u00e3o conseguiu concluir a verifica\u00e7\u00e3o. a atualiza\u00e7\u00e3o baixada continua aqui.\n\nk271 = a verifica\u00e7\u00e3o falhou\n\nk272 = o download n\u00e3o terminou.\n\nk273 = o download n\u00e3o terminou. a vers\u00e3o { $downloaded } continua baixada.\n\nk274 = o download falhou\n\nk275 = a atualiza\u00e7\u00e3o baixada continua aqui. o di\u00e1rio a instala na pr\u00f3xima vez que o app do di\u00e1rio iniciar.\n\nk276 = a atualiza\u00e7\u00e3o baixada n\u00e3o est\u00e1 mais dispon\u00edvel. busque uma atualiza\u00e7\u00e3o novamente.\n\nk277 = a atualiza\u00e7\u00e3o n\u00e3o terminou\n\nk278 = a atualiza\u00e7\u00e3o n\u00e3o conseguiu come\u00e7ar. a atualiza\u00e7\u00e3o baixada continua aqui.\n\nk279 = a atualiza\u00e7\u00e3o n\u00e3o come\u00e7ou\n\nk280 = journal { $version }\n\nk281 = com que frequ\u00eancia\n\nk282 = instalar agora\n\nk283 = o app do di\u00e1rio est\u00e1 aplicando a atualiza\u00e7\u00e3o.\n\nk284 = instalando { $downloaded }\n\nk285 = agora h\u00e1 pouco\n\nk286 = \u00faltima verifica\u00e7\u00e3o { $relative }\n\nk287 = todo m\u00eas\n\nk288 = nunca buscou atualiza\u00e7\u00f5es\n\nk289 = n\u00e3o foi poss\u00edvel salvar suas configura\u00e7\u00f5es de atualiza\u00e7\u00e3o. verifique o arquivo de configura\u00e7\u00f5es do app e tente novamente.\n\nk290 = nenhum dado de uso \u00e9 enviado. uma verifica\u00e7\u00e3o busca a lista de vers\u00f5es. um download em segundo plano s\u00f3 acontece em uma conex\u00e3o sem restri\u00e7\u00f5es.\n\nk291 = a vers\u00e3o { $downloaded } foi baixada. o di\u00e1rio a instala na pr\u00f3xima vez que o app do di\u00e1rio iniciar.\n\nk292 = tentar verificar de novo\n\nk293 = tentar baixar de novo\n\nk294 = este build n\u00e3o consegue buscar atualiza\u00e7\u00f5es sozinho.\n\nk295 = as atualiza\u00e7\u00f5es est\u00e3o indispon\u00edveis\n\nk296 = o di\u00e1rio est\u00e1 atualizado\n\nk297 = toda semana\n\nk298 = o que aconteceu\n\nk299 = seus dispositivos\n\n",
"id": "k0 = pasangkan perangkat\n\nk1 = buka terminal\n\nk2 = tidak ada yang dipindahkan. jurnal Anda selalu ada di sini.\n\nk3 = cadangan menjaga jurnal Anda tetap aman. siapkan pencadangan dari jurnal Anda.\n\nk4 = cadangan\n\nk5 = solstone\n\nk6 = browser Anda tidak terbuka.\n\nk7 = jendela ini akan lanjut ke langkah berikutnya setelah Anda selesai.\n\nk8 = selesaikan penyiapan di browser\n\nk9 = batal\n\nk10 = pilih\n\nk11 = tutup\n\nk12 = ini jurnal Anda\n\nk13 = lanjutkan\n\nk14 = lanjutkan di aplikasi solstone\n\nk15 = disalin \u2713\n\nk16 = disalin\n\nk17 = salin\n\nk18 = tidak dapat menyalin. pilih teks lalu salin.\n\nk19 = salin tautan pemasangan\n\nk20 = kedaluwarsa dalam { $time }\n\nk21 = pasangkan perangkat dan perangkat itu akan bergabung ke jurnal Anda.\n\nk22 = belum ada perangkat\n\nk23 = tidak dapat memuat perangkat Anda\n\nk24 = memuat perangkat\u2026\n\nk25 = mulai jurnal, lalu coba lagi.\n\nk26 = jurnal Anda tidak berjalan\n\nk27 = jurnal lain\n\nk28 = perangkat\n\nk29 = disk terpakai\n\nk30 = tidak berjalan\n\nk31 = tidak berjalan\n\nk32 = berjalan\n\nk33 = memulai\u2026\n\nk34 = berhenti\n\nk35 = menghentikan\u2026\n\nk36 = unduh aplikasi solstone untuk windows\n\nk37 = { $done } dari { $total }\n\nk38 = task_installed harus berupa boolean\n\nk39 = jurnal tidak menjelaskan alasannya\n\nk40 = tidak dapat menjalankan { \"solstone journal\" }: { $error }\n\nk41 = tidak dapat menjalankan perintah jurnal. coba lagi.\n\nk42 = unduhan itu bukan yang sedang ditampilkan di layar\n\nk43 = flow intent { $intent } tidak dikenal\n\nk44 = folder itu tidak ada\n\nk45 = tidak dapat membuka pemilih folder. coba lagi.\n\nk46 = pilih tempat jurnal Anda berada\n\nk47 = penyiapan sudah dimulai di aplikasi solstone. buka aplikasi itu untuk menyelesaikannya.\n\nk48 = tidak dapat melewati penyiapan aplikasi. tutup dan buka ulang aplikasi jurnal untuk memeriksa penyiapan.\n\nk49 = tidak dapat melanjutkan di aplikasi solstone. coba lagi.\n\nk50 = gambar ikon bukan byte\n\nk51 = terlalu banyak gambar ikon\n\nk52 = tidak ada gambar ikon\n\nk53 = tidak ada gambar ikon\n\nk54 = tidak ada ukuran ikon\n\nk55 = gambar ikon { $side } px bukan PNG { $side } px\n\nk56 = ukuran ikon { $side } tidak terduga\n\nk57 = itu bukan alamat jurnal Anda\n\nk58 = jurnal tidak menjawab\n\nk59 = jurnal Anda menjawab { $status }\n\nk60 = jurnal Anda tidak menjawab seperti yang diharapkan. coba lagi.\n\nk61 = tanda itu bukan yang sedang ditampilkan di layar\n\nk62 = tindakan lain sedang berjalan. tunggu sampai selesai, lalu coba lagi.\n\nk63 = halaman itu bukan halaman yang dibuka aplikasi\n\nk64 = itu bukan tautan pemasangan\n\nk65 = parameter on tidak ada\n\nk66 = tidak dapat menyimpan daftar jurnal Anda. periksa file pengaturan aplikasi lalu coba lagi.\n\nk67 = tujuan pengalihan tidak terduga\n\nk68 = permintaan { $command } tidak dikenal\n\nk69 = { $method } { $path } bukan rute jurnal yang digunakan aplikasi\n\nk70 = PC ini tidak memiliki Microsoft Edge WebView2 Runtime. instal WebView2 Runtime dari Microsoft, lalu buka journal lagi.\n\nk71 = tindakan penyiapan native tidak tersedia di build ini\n\nk72 = selesaikan penyiapan di aplikasi solstone sebelum mengganti jurnal.\n\nk73 = tidak dapat memeriksa status penyiapan aplikasi, jadi Anda tidak dapat mengganti jurnal saat ini. tutup dan buka ulang aplikasi jurnal untuk memeriksa lagi. jika tetap terkunci, hubungi dukungan.\n\nk74 = JSON teks penyiapan tidak valid: { $error }\n\nk75 = urutan penyiapan tidak tersedia di build ini\n\nk76 = tidak dapat memulai penyiapan: { $error }\n\nk77 = tidak dapat memulai penyiapan. coba lagi.\n\nk78 = status penyiapan jurnal tidak dapat dibaca\n\nk79 = penyiapan tidak selesai\n\nk80 = penyiapan tidak selesai: { $error }\n\nk81 = windows tidak dapat membuka { $target }\n\nk82 = tidak dapat membuka folder itu.\n\nk83 = tidak dapat membuka daftar aplikasi startup (kesalahan windows { $opened })\n\nk84 = tidak dapat membuka daftar aplikasi startup. coba lagi.\n\nk85 = tidak dapat mengubah daftar aplikasi startup (kesalahan windows { $result })\n\nk86 = tidak dapat mengubah daftar aplikasi startup. coba lagi.\n\nk87 = jurnal tidak melaporkan status\n\nk88 = skema status { $schema } tidak terduga\n\nk89 = tidak dapat menyimpan langkah ini. coba lagi.\n\nk90 = tidak dapat membuka terminal: { $error }\n\nk91 = tidak dapat membuka terminal. coba lagi.\n\nk92 = pilihan pemikiran tidak diketahui\n\nk93 = pemikiran lokal tidak tersedia di perangkat ini\n\nk94 = aplikasi jurnal tidak dapat membuka jendelanya.{ \"\\u000a\" }{ $reason }\n\nk95 = aplikasi jurnal tidak dapat membuka jendelanya. mulai ulang aplikasi jurnal lalu coba lagi.\n\nk96 = status\n\nk97 = berjalan\n\nk98 = aplikasi ini menjaga jurnal Anda tetap berjalan di PC ini. jurnal Anda sendiri terbuka di browser.\n\nk99 = jurnal Anda, sekilas\n\nk100 = jurnal ditemukan\n\nk101 = terakhir terlihat { $relative }\n\nk102 = terakhir terlihat baru saja\n\nk103 = terakhir terlihat baru saja \u00b7 dipasangkan { $date }\n\nk104 = terakhir terlihat { $relative } \u00b7 dipasangkan { $date }\n\nk105 = waktu terakhir terlihat tidak diketahui\n\nk106 = waktu terakhir terlihat tidak diketahui \u00b7 dipasangkan { $date }\n\nk107 = buka tautan pemasangan baru untuk memasangkan perangkat.\n\nk108 = tautan pemasangan kedaluwarsa\n\nk109 = lokasi\n\nk110 = untuk mengganti jurnal, selesaikan penyiapan di aplikasi solstone atau lewati langkah itu. Anda dapat memasangkan aplikasi nanti di bagian perangkat.\n\nk111 = lewati penyiapan aplikasi\n\nk112 = penyiapan berhenti.\n\nk113 = jika Anda memulihkan cadangan jurnal ini di sana, jurnal baru itu akan mengambil alihnya, dan pencadangan jurnal ini berhenti sampai Anda mengaktifkannya lagi.\n\nk114 = jurnal lain di PC ini\n\nk115 = keduanya memiliki tanda yang sama, jadi perangkat Anda akan terhubung ke jurnal yang sedang berjalan.\n\nk116 = jurnal di { $path } berbagi cadangan terenkripsi ini, yang dioperasikan oleh sol pbc, dan hanya satu yang dapat menggunakannya. jika pencadangan jurnal ini berhenti, aktifkan lagi di bagian cadangan.\n\nk117 = mulai jurnal baru\n\nk118 = jurnal Anda di { $path } berhenti dan tetap di sana, tidak berubah. berikutnya penyiapan dimulai, dan di situ Anda dapat memulihkan dari cadangan.\n\nk119 = mulai jurnal baru?\n\nk120 = jurnal Anda berhenti dan tetap di foldernya, tidak berubah. selama penyiapan Anda dapat memulihkan dari cadangan, dan Anda dapat kembali ke jurnal ini di sini.\n\nk121 = beralih\n\nk122 = jurnal Anda di { $path } berhenti dan tetap di sana, tidak berubah. Anda dapat kembali ke jurnal itu di sini.\n\nk123 = beralih ke jurnal di { $path }?\n\nk124 = beralih ke jurnal ini\n\nk125 = mari buat jurnal Anda di PC ini\n\nk126 = hapus PIN dasbor\n\nk127 = kenangan Anda tetap di jurnal Anda. dasbor akan terbuka tanpa PIN di setiap perangkat.\n\nk128 = hapus PIN\n\nk129 = tidak dapat menghapus PIN dasbor. coba lagi.\n\nk130 = PIN dasbor nonaktif.\n\nk131 = hapus PIN dasbor?\n\nk132 = jurnal Anda, belum disiapkan\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = jurnal\u00b7Anda\n\nk135 = tanda jurnal Anda, tidak tersedia saat ini\n\nk136 = tanda\u00b7tidak tersedia\n\nk137 = mengunduh\u2026\n\nk138 = perbaiki atau instal ulang aplikasi jurnal, lalu mulai ulang jurnal Anda.\n\nk139 = tutup jurnal Anda untuk perangkat di jaringan Anda? perangkat mana pun yang sedang terhubung melalui jaringan Anda akan terputus.\n\nk140 = tutup untuk perangkat di jaringan Anda\n\nk141 = tertutup untuk perangkat di jaringan Anda\n\nk142 = aplikasi solstone di PC ini tetap dapat dipasangkan dari sini, begitu juga perangkat lain setelah jaringan pribadi Anda aktif. untuk memasangkan ponsel atau komputer lain melalui jaringan Anda sendiri, buka jurnal Anda untuk jaringan itu.\n\nk143 = aplikasi solstone di PC ini tetap dapat dipasangkan dari sini, begitu juga perangkat lain setelah jaringan pribadi Anda aktif. untuk memasangkan ponsel atau komputer lain melalui jaringan Anda sendiri, buka jurnal Anda untuk jaringan itu. windows mungkin kemudian menanyakan apakah journal boleh menggunakan jaringan, dan pada akun standar administrator harus mengizinkannya.\n\nk144 = tidak dapat mengubah apakah jurnal Anda terbuka untuk perangkat di jaringan Anda. coba lagi.\n\nk145 = tidak dapat memeriksa apakah jurnal Anda terbuka untuk perangkat di jaringan Anda.\n\nk146 = perangkat tidak dapat terhubung ke jurnal Anda saat ini.\n\nk147 = terbuka untuk perangkat di jaringan Anda\n\nk148 = jurnal Anda tetap terbuka untuk perangkat di jaringan Anda selama \"agen di jaringan Anda\" aktif.\n\nk149 = jurnal Anda tetap terbuka untuk perangkat di jaringan Anda selama \"agen di jaringan Anda\" aktif. jika windows tidak bertanya dan perangkat tetap tidak dapat terhubung ke jurnal Anda, pilihan sebelumnya di windows mungkin memblokir journal. administrator dapat mengizinkannya di Keamanan Windows, di bawah Firewall & perlindungan jaringan \u203a Izinkan aplikasi melalui firewall.\n\nk150 = buka untuk perangkat di jaringan Anda\n\nk151 = perangkat di jaringan yang sama dapat dipasangkan langsung dengan jurnal Anda.\n\nk152 = perangkat di jaringan yang sama dapat langsung dipasangkan dengan jurnal Anda. jika windows tidak bertanya dan perangkat tetap tidak dapat terhubung ke jurnal Anda, pilihan sebelumnya di windows mungkin memblokir journal. administrator dapat mengizinkannya di Keamanan Windows, di bawah Firewall & perlindungan jaringan \u203a Izinkan aplikasi melalui firewall.\n\nk153 = jurnal Anda tetap terbuka untuk perangkat di jaringan Anda selama \"agen di jaringan Anda\" aktif. akses itu ditutup saat Anda menonaktifkannya di bagian agen, di jurnal Anda.\n\nk154 = jurnal Anda tetap terbuka untuk perangkat di jaringan Anda selama \"agen di jaringan Anda\" aktif. akses itu ditutup saat Anda menonaktifkannya di bagian agen, di jurnal Anda. jika windows tidak bertanya dan perangkat tetap tidak dapat terhubung ke jurnal Anda, pilihan sebelumnya di windows mungkin memblokir journal. administrator dapat mengizinkannya di Keamanan Windows, di bawah Firewall & perlindungan jaringan \u203a Izinkan aplikasi melalui firewall.\n\nk155 = belum pernah terhubung\n\nk156 = belum pernah terhubung \u00b7 dipasangkan { $date }\n\nk157 = buka cadangan\n\nk158 = buka halaman penyiapan\n\nk159 = buka tautan pemasangan baru\n\nk160 = buka jurnal Anda\n\nk161 = try opening the page again\n\nk162 = satu jurnal berjalan di satu komputer pada satu waktu, dan akun lain di sini sedang menjalankan jurnalnya sendiri. jurnal Anda dapat mulai setelah akun itu menghentikan jurnalnya atau keluar dari sesi.\n\nk163 = jurnal milik akun lain sedang berjalan di komputer ini\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = pasangkan aplikasi solstone di PC ini\n\nk166 = selesai\n\nk167 = \"{ $label }\" sekarang dapat terhubung ke jurnal Anda\n\nk168 = perangkat baru sekarang dapat terhubung ke jurnal Anda\n\nk169 = di perangkat itu, pastikan tanda yang sama ditampilkan, lalu jawab di sana. bukan Anda yang memasangkannya?\n\nk170 = di perangkat itu, pastikan tanda yang sama ditampilkan, lalu jawab di sana. perangkat itu dapat terhubung ke jurnal Anda dari mana saja. bukan Anda yang memasangkannya?\n\nk171 = jika aplikasi solstone bertanya, pastikan tanda yang sama ditampilkan, lalu jawab di sana. bukan Anda yang memasangkannya?\n\nk172 = tidak dapat melepaskan pemasangan perangkat ini. coba lagi, atau keluarkan perangkat ini di bagian perangkat.\n\nk173 = pemasangan dilepaskan. perangkat tidak dapat terhubung ke jurnal Anda sampai dipasangkan lagi.\n\nk174 = lepaskan pemasangan perangkat ini\n\nk175 = jurnal Anda tertutup untuk perangkat di jaringan Anda, jadi perangkat lain belum dapat terhubung secara langsung. buka jurnal Anda untuk perangkat di jaringan Anda, atau aktifkan jaringan pribadi Anda untuk memasangkan perangkat dari mana saja. aplikasi solstone di PC ini tetap dapat dipasangkan.\n\nk176 = kode pemasangan\n\nk177 = tidak dapat membuka pemasangan\n\nk178 = pindai kode ini atau buka tautan pemasangan di perangkat yang ingin ditambahkan.\n\nk179 = membuka pemasangan\u2026\n\nk180 = tautan pemasangan ini hanya berfungsi untuk aplikasi solstone di PC ini. tautan sudah disalin, jadi tempelkan ke aplikasi solstone untuk memasangkannya.\n\nk181 = tautan pemasangan ini hanya berfungsi untuk aplikasi solstone di PC ini. salin tautannya, lalu tempelkan ke aplikasi solstone untuk memasangkannya.\n\nk182 = cadangan\n\nk183 = perangkat\n\nk184 = beranda\n\nk185 = lokasi\n\nk186 = status berjalan\n\nk187 = startup\n\nk188 = pembaruan\n\nk189 = jurnal lain\n\nk190 = tutup journal\n\nk191 = menghentikan jurnal Anda\u2026\n\nk192 = aktifkan jaringan pribadi di jurnal Anda \u2192\n\nk193 = keluarkan\n\nk194 = { $name } kehilangan akses ke jurnal Anda. Anda dapat memasangkannya lagi nanti.\n\nk195 = tidak dapat mengeluarkan perangkat ini\n\nk196 = keluarkan { $name }?\n\nk197 = mulai ulang\n\nk198 = status berjalan \u2192\n\nk199 = aplikasi solstone\n\nk200 = berjalan di PC ini. mikrofon, layar, dan suara komputer Anda masing-masing tetap nonaktif sampai Anda mengaktifkannya.\n\nk201 = jurnal Anda\n\nk202 = apa yang disiapkan\n\nk203 = folder jurnal\n\nk204 = folder ini tumpang tindih dengan jurnal lain di PC ini. pilih folder lain.\n\nk205 = semua yang disimpan jurnal Anda tetap di folder ini, di PC ini.\n\nk206 = tempat jurnal Anda berada\n\nk207 = kembali ke jurnal di { $path }\n\nk208 = jurnal Anda\n\nk209 = berada di PC ini dan menyimpan semua yang masuk ke dalamnya.\n\nk210 = permintaan model tetap di PC ini. jika Anda melanjutkan, unduhan akan dimulai.\n\nk211 = masukkan nama Anda sebagai teks biasa.\n\nk212 = masukkan nama, bukan jalur file.\n\nk213 = masukkan nama yang biasa Anda gunakan, bukan label umum. jurnal Anda menggunakannya untuk membedakan Anda dari orang lain.\n\nk214 = masukkan nama yang ingin dipakai jurnal Anda.\n\nk215 = jurnal Anda menggunakannya di ringkasan dan transkrip, serta untuk mengenali mana suara Anda. Anda dapat mengubahnya kapan saja di pengaturan.\n\nk216 = nama Anda\n\nk217 = nama depan, atau nama panggilan Anda\n\nk218 = di PC ini\n\nk219 = pulihkan dari cadangan\n\nk220 = mulai otomatis setelah Anda masuk ke PC ini.\n\nk221 = mulai penyiapan\n\nk222 = langkah { $n } dari 8\n\nk223 = penyiapan berhenti sebelum selesai.\n\nk224 = ini dapat memerlukan waktu sekitar satu menit.\n\nk225 = jurnal Anda tetap di PC ini apa pun pilihan Anda. ini hanya menentukan tempat pemikiran berlangsung.\n\nk226 = pemikiran\n\nk227 = membantu jurnal Anda memahami apa yang disimpannya. Anda memilih tempatnya selama penyiapan, atau nanti.\n\nk228 = di mana pemikiran berlangsung?\n\nk229 = menyiapkan jurnal Anda\n\nk230 = tampilkan di File Explorer\n\nk231 = peluncuran saat masuk gagal\n\nk232 = { $i18nCategory ->\n   *[other] { NUMBER($quantity, useGrouping: 0) } byte\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = mulai\n\nk238 = mulai jurnal saat Anda masuk\n\nk239 = startup\n\nk240 = tidak dapat membaca status jurnal\n\nk241 = menyiapkan model\n\nk242 = memeriksa PC ini\n\nk243 = mengunduh model\n\nk244 = menyiapkan jurnal Anda\n\nk245 = memulai jurnal Anda\n\nk246 = hentikan\n\nk247 = journal\n\nk248 = coba lagi\n\nk249 = tidak diketahui\n\nk250 = perangkat tanpa nama\n\nk251 = tidak dapat menyelesaikan tindakan pembaruan itu. coba lagi.\n\nk252 = periksa pembaruan secara otomatis\n\nk253 = unduh pembaruan di latar belakang\n\nk254 = pembaruan otomatis\n\nk255 = aplikasi jurnal akan mengunduhnya di latar belakang saat koneksi ini mengizinkannya.\n\nk256 = versi { $target } tersedia\n\nk257 = periksa lagi\n\nk258 = periksa sekarang\n\nk259 = memeriksa\u2026\n\nk260 = versi { $downloaded } sudah diunduh. memeriksa versi yang lebih baru\u2026\n\nk261 = setiap hari\n\nk262 = koneksi ini termasuk koneksi terukur, jadi unduhan menunggu.\n\nk263 = koneksi ini tidak mengizinkan unduhan di latar belakang, jadi unduhan menunggu.\n\nk264 = koneksi ini sedang roaming, jadi unduhan menunggu.\n\nk265 = tidak diketahui apakah koneksi ini mengizinkan unduhan di latar belakang, jadi unduhan menunggu.\n\nk266 = unduh\n\nk267 = versi { $downloaded } tetap terunduh sampai yang baru selesai.\n\nk268 = mengunduh { $target }\n\nk269 = jurnal tidak dapat menyelesaikan pemeriksaan.\n\nk270 = jurnal tidak dapat menyelesaikan pemeriksaan. pembaruan yang diunduh masih ada di sini.\n\nk271 = pemeriksaan gagal\n\nk272 = unduhan tidak selesai.\n\nk273 = unduhan tidak selesai. versi { $downloaded } masih terunduh.\n\nk274 = unduhan gagal\n\nk275 = pembaruan yang diunduh masih ada di sini. jurnal menginstalnya saat aplikasi jurnal dimulai berikutnya.\n\nk276 = pembaruan yang diunduh tidak lagi tersedia. periksa pembaruan lagi.\n\nk277 = pembaruan tidak selesai\n\nk278 = pembaruan tidak dapat dimulai. pembaruan yang diunduh masih ada di sini.\n\nk279 = pembaruan tidak dimulai\n\nk280 = journal { $version }\n\nk281 = seberapa sering\n\nk282 = instal sekarang\n\nk283 = aplikasi jurnal sedang menerapkan pembaruan.\n\nk284 = menginstal { $downloaded }\n\nk285 = baru saja\n\nk286 = terakhir diperiksa { $relative }\n\nk287 = setiap bulan\n\nk288 = belum pernah memeriksa pembaruan\n\nk289 = tidak dapat menyimpan pengaturan pembaruan Anda. periksa file pengaturan aplikasi lalu coba lagi.\n\nk290 = tidak ada data penggunaan yang dikirim. pemeriksaan mengambil daftar versi. unduhan latar belakang hanya berjalan di koneksi tanpa batasan.\n\nk291 = versi { $downloaded } sudah diunduh. jurnal menginstalnya saat aplikasi jurnal dimulai berikutnya.\n\nk292 = coba periksa lagi\n\nk293 = coba unduh lagi\n\nk294 = build ini tidak dapat memeriksa pembaruan secara mandiri.\n\nk295 = pembaruan tidak tersedia\n\nk296 = jurnal sudah terkini\n\nk297 = setiap minggu\n\nk298 = apa yang terjadi\n\nk299 = perangkat Anda\n\n",
"ja": "k0 = \u30c7\u30d0\u30a4\u30b9\u3092\u30da\u30a2\u30ea\u30f3\u30b0\n\nk1 = \u30bf\u30fc\u30df\u30ca\u30eb\u3092\u958b\u304f\n\nk2 = \u4f55\u3082\u79fb\u52d5\u3057\u3066\u3044\u307e\u305b\u3093\u3002\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u6700\u521d\u304b\u3089\u3053\u3053\u306b\u3042\u308a\u307e\u3057\u305f\u3002\n\nk3 = \u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u306f\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u5b88\u308a\u307e\u3059\u3002\u30b8\u30e3\u30fc\u30ca\u30eb\u304b\u3089\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk4 = \u30d0\u30c3\u30af\u30a2\u30c3\u30d7\n\nk5 = solstone\n\nk6 = \u30d6\u30e9\u30a6\u30b6\u304c\u958b\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\n\nk7 = \u5b8c\u4e86\u3059\u308b\u3068\u3001\u3053\u306e\u30a6\u30a3\u30f3\u30c9\u30a6\u306f\u6b21\u306b\u9032\u307f\u307e\u3059\u3002\n\nk8 = \u30d6\u30e9\u30a6\u30b6\u3067\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u5b8c\u4e86\n\nk9 = \u30ad\u30e3\u30f3\u30bb\u30eb\n\nk10 = \u9078\u629e\n\nk11 = \u9589\u3058\u308b\n\nk12 = \u3053\u308c\u304c\u81ea\u5206\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u3067\u3059\n\nk13 = \u7d9a\u3051\u308b\n\nk14 = solstone\u30a2\u30d7\u30ea\u3067\u7d9a\u3051\u308b\n\nk15 = \u30b3\u30d4\u30fc\u3057\u307e\u3057\u305f \u2713\n\nk16 = \u30b3\u30d4\u30fc\u3057\u307e\u3057\u305f\n\nk17 = \u30b3\u30d4\u30fc\n\nk18 = \u30b3\u30d4\u30fc\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u30c6\u30ad\u30b9\u30c8\u3092\u9078\u629e\u3057\u3066\u30b3\u30d4\u30fc\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk19 = \u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u3092\u30b3\u30d4\u30fc\n\nk20 = \u3042\u3068{ $time }\u3067\u671f\u9650\u5207\u308c\n\nk21 = \u30c7\u30d0\u30a4\u30b9\u3092\u30da\u30a2\u30ea\u30f3\u30b0\u3059\u308b\u3068\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u3064\u306a\u304c\u308a\u307e\u3059\u3002\n\nk22 = \u30c7\u30d0\u30a4\u30b9\u306f\u307e\u3060\u3042\u308a\u307e\u305b\u3093\n\nk23 = \u30c7\u30d0\u30a4\u30b9\u3092\u8aad\u307f\u8fbc\u3081\u307e\u305b\u3093\u3067\u3057\u305f\n\nk24 = \u30c7\u30d0\u30a4\u30b9\u3092\u8aad\u307f\u8fbc\u3093\u3067\u3044\u307e\u3059\u2026\n\nk25 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u8d77\u52d5\u3057\u3066\u304b\u3089\u3001\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk26 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u5b9f\u884c\u3055\u308c\u3066\u3044\u307e\u305b\u3093\n\nk27 = \u5225\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\n\nk28 = \u30c7\u30d0\u30a4\u30b9\n\nk29 = \u30c7\u30a3\u30b9\u30af\u4f7f\u7528\u91cf\n\nk30 = \u5b9f\u884c\u3057\u3066\u3044\u307e\u305b\u3093\n\nk31 = \u5b9f\u884c\u3057\u3066\u3044\u307e\u305b\u3093\n\nk32 = \u5b9f\u884c\u4e2d\n\nk33 = \u8d77\u52d5\u3057\u3066\u3044\u307e\u3059\u2026\n\nk34 = \u505c\u6b62\u6e08\u307f\n\nk35 = \u505c\u6b62\u3057\u3066\u3044\u307e\u3059\u2026\n\nk36 = windows\u7528\u306esolstone\u30a2\u30d7\u30ea\u3092\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\n\nk37 = { $done }/{ $total }\n\nk38 = task_installed\u306f\u30d6\u30fc\u30eb\u5024\u3067\u3042\u308b\u5fc5\u8981\u304c\u3042\u308a\u307e\u3059\n\nk39 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304b\u3089\u7406\u7531\u304c\u8fd4\u3055\u308c\u307e\u305b\u3093\u3067\u3057\u305f\n\nk40 = { \"solstone journal\" }\u3092\u5b9f\u884c\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f: { $error }\n\nk41 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30b3\u30de\u30f3\u30c9\u3092\u5b9f\u884c\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk42 = \u305d\u306e\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u306f\u753b\u9762\u306b\u8868\u793a\u3055\u308c\u3066\u3044\u308b\u3082\u306e\u3068\u7570\u306a\u308a\u307e\u3059\n\nk43 = \u4e0d\u660e\u306a\u30d5\u30ed\u30fc\u30a4\u30f3\u30c6\u30f3\u30c8: { $intent }\n\nk44 = \u305d\u306e\u30d5\u30a9\u30eb\u30c0\u306f\u5b58\u5728\u3057\u307e\u305b\u3093\n\nk45 = \u30d5\u30a9\u30eb\u30c0\u9078\u629e\u30c0\u30a4\u30a2\u30ed\u30b0\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk46 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u5834\u6240\u3092\u9078\u3093\u3067\u304f\u3060\u3055\u3044\n\nk47 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u306f\u3059\u3067\u306bsolstone\u30a2\u30d7\u30ea\u3067\u59cb\u307e\u3063\u3066\u3044\u307e\u3059\u3002\u30a2\u30d7\u30ea\u3092\u958b\u3044\u3066\u5b8c\u4e86\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk48 = \u30a2\u30d7\u30ea\u306e\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u30b9\u30ad\u30c3\u30d7\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002journal\u30a2\u30d7\u30ea\u3092\u7d42\u4e86\u3057\u3066\u958b\u304d\u76f4\u3057\u3001\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u78ba\u8a8d\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk49 = solstone\u30a2\u30d7\u30ea\u3067\u7d9a\u3051\u3089\u308c\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk50 = \u30a2\u30a4\u30b3\u30f3\u753b\u50cf\u304c\u30d0\u30a4\u30c8\u30c7\u30fc\u30bf\u3067\u306f\u3042\u308a\u307e\u305b\u3093\n\nk51 = \u30a2\u30a4\u30b3\u30f3\u753b\u50cf\u304c\u591a\u3059\u304e\u307e\u3059\n\nk52 = \u30a2\u30a4\u30b3\u30f3\u753b\u50cf\u304c\u3042\u308a\u307e\u305b\u3093\n\nk53 = \u30a2\u30a4\u30b3\u30f3\u753b\u50cf\u304c\u3042\u308a\u307e\u305b\u3093\n\nk54 = \u30a2\u30a4\u30b3\u30f3\u30b5\u30a4\u30ba\u304c\u3042\u308a\u307e\u305b\u3093\n\nk55 = { $side } px\u306e\u30a2\u30a4\u30b3\u30f3\u753b\u50cf\u304c{ $side } px\u306ePNG\u3067\u306f\u3042\u308a\u307e\u305b\u3093\n\nk56 = \u4e88\u671f\u3057\u306a\u3044\u30a2\u30a4\u30b3\u30f3\u30b5\u30a4\u30ba: { $side }\n\nk57 = \u305d\u308c\u306f\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30a2\u30c9\u30ec\u30b9\u3067\u306f\u3042\u308a\u307e\u305b\u3093\n\nk58 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304b\u3089\u5fdc\u7b54\u304c\u3042\u308a\u307e\u305b\u3093\n\nk59 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304c{ $status }\u3092\u8fd4\u3057\u307e\u3057\u305f\n\nk60 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304b\u3089\u4e88\u671f\u3057\u305f\u5fdc\u7b54\u304c\u8fd4\u3055\u308c\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk61 = \u305d\u306e\u3057\u308b\u3057\u306f\u753b\u9762\u306b\u8868\u793a\u3055\u308c\u3066\u3044\u308b\u3082\u306e\u3068\u7570\u306a\u308a\u307e\u3059\n\nk62 = \u5225\u306e\u51e6\u7406\u304c\u3059\u3067\u306b\u5b9f\u884c\u4e2d\u3067\u3059\u3002\u5b8c\u4e86\u3059\u308b\u307e\u3067\u5f85\u3063\u3066\u304b\u3089\u3001\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk63 = \u305d\u306e\u30da\u30fc\u30b8\u306f\u3053\u306e\u30a2\u30d7\u30ea\u3067\u958b\u3051\u307e\u305b\u3093\n\nk64 = \u305d\u308c\u306f\u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u3067\u306f\u3042\u308a\u307e\u305b\u3093\n\nk65 = on\u30d1\u30e9\u30e1\u30fc\u30bf\u30fc\u304c\u3042\u308a\u307e\u305b\u3093\n\nk66 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u4e00\u89a7\u3092\u4fdd\u5b58\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u30a2\u30d7\u30ea\u306e\u8a2d\u5b9a\u30d5\u30a1\u30a4\u30eb\u3092\u78ba\u8a8d\u3057\u3066\u3001\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk67 = \u4e88\u671f\u3057\u306a\u3044\u30ea\u30c0\u30a4\u30ec\u30af\u30c8\u5148\u3067\u3059\n\nk68 = \u4e0d\u660e\u306a\u30ea\u30af\u30a8\u30b9\u30c8: { $command }\n\nk69 = { $method } { $path }\u306f\u3053\u306e\u30a2\u30d7\u30ea\u304c\u4f7f\u3046\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u7d4c\u8def\u3067\u306f\u3042\u308a\u307e\u305b\u3093\n\nk70 = \u3053\u306ePC\u306b\u306fMicrosoft Edge WebView2 Runtime\u304c\u3042\u308a\u307e\u305b\u3093\u3002Microsoft\u304b\u3089WebView2 Runtime\u3092\u30a4\u30f3\u30b9\u30c8\u30fc\u30eb\u3057\u3066\u304b\u3089\u3001journal\u30a2\u30d7\u30ea\u3092\u3082\u3046\u4e00\u5ea6\u958b\u3044\u3066\u304f\u3060\u3055\u3044\u3002\n\nk71 = \u3053\u306e\u30d3\u30eb\u30c9\u3067\u306f\u30cd\u30a4\u30c6\u30a3\u30d6\u306e\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u64cd\u4f5c\u306f\u5229\u7528\u3067\u304d\u307e\u305b\u3093\n\nk72 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u5909\u66f4\u3059\u308b\u524d\u306b\u3001solstone\u30a2\u30d7\u30ea\u3067\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u5b8c\u4e86\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk73 = \u30a2\u30d7\u30ea\u306e\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u72b6\u614b\u3092\u78ba\u8a8d\u3067\u304d\u306a\u304b\u3063\u305f\u305f\u3081\u3001\u4eca\u306f\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u5909\u66f4\u3067\u304d\u307e\u305b\u3093\u3002journal\u30a2\u30d7\u30ea\u3092\u9589\u3058\u3066\u958b\u304d\u76f4\u3057\u3001\u3082\u3046\u4e00\u5ea6\u78ba\u8a8d\u3057\u3066\u304f\u3060\u3055\u3044\u3002\u30ed\u30c3\u30af\u3055\u308c\u305f\u307e\u307e\u306e\u5834\u5408\u306f\u3001\u30b5\u30dd\u30fc\u30c8\u306b\u304a\u554f\u3044\u5408\u308f\u305b\u304f\u3060\u3055\u3044\u3002\n\nk74 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u6587\u8a00\u306eJSON\u304c\u7121\u52b9\u3067\u3059: { $error }\n\nk75 = \u3053\u306e\u30d3\u30eb\u30c9\u3067\u306f\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u306e\u624b\u9806\u306f\u5229\u7528\u3067\u304d\u307e\u305b\u3093\n\nk76 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u958b\u59cb\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f: { $error }\n\nk77 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u958b\u59cb\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk78 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u72b6\u614b\u3092\u8aad\u307f\u53d6\u308c\u307e\u305b\u3093\u3067\u3057\u305f\n\nk79 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u304c\u5b8c\u4e86\u3057\u307e\u305b\u3093\u3067\u3057\u305f\n\nk80 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u304c\u5b8c\u4e86\u3057\u307e\u305b\u3093\u3067\u3057\u305f: { $error }\n\nk81 = windows\u306f{ $target }\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\n\nk82 = \u305d\u306e\u30d5\u30a9\u30eb\u30c0\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\u3002\n\nk83 = \u30b9\u30bf\u30fc\u30c8\u30a2\u30c3\u30d7\u30a2\u30d7\u30ea\u306e\u4e00\u89a7\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\uff08windows\u30a8\u30e9\u30fc{ $opened }\uff09\n\nk84 = \u30b9\u30bf\u30fc\u30c8\u30a2\u30c3\u30d7\u30a2\u30d7\u30ea\u306e\u4e00\u89a7\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk85 = \u30b9\u30bf\u30fc\u30c8\u30a2\u30c3\u30d7\u30a2\u30d7\u30ea\u306e\u4e00\u89a7\u3092\u5909\u66f4\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\uff08windows\u30a8\u30e9\u30fc{ $result }\uff09\n\nk86 = \u30b9\u30bf\u30fc\u30c8\u30a2\u30c3\u30d7\u30a2\u30d7\u30ea\u306e\u4e00\u89a7\u3092\u5909\u66f4\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk87 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304b\u3089\u30b9\u30c6\u30fc\u30bf\u30b9\u304c\u8fd4\u3055\u308c\u307e\u305b\u3093\u3067\u3057\u305f\n\nk88 = \u4e88\u671f\u3057\u306a\u3044\u30b9\u30c6\u30fc\u30bf\u30b9\u30b9\u30ad\u30fc\u30de: { $schema }\n\nk89 = \u3053\u306e\u624b\u9806\u3092\u4fdd\u5b58\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk90 = \u30bf\u30fc\u30df\u30ca\u30eb\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f: { $error }\n\nk91 = \u30bf\u30fc\u30df\u30ca\u30eb\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk92 = \u4e0d\u660e\u306a\u601d\u8003\u306e\u9078\u629e\u80a2\u3067\u3059\n\nk93 = \u30ed\u30fc\u30ab\u30eb\u306e\u601d\u8003\u306f\u3001\u3053\u306e\u30c7\u30d0\u30a4\u30b9\u3067\u306f\u5229\u7528\u3067\u304d\u307e\u305b\u3093\n\nk94 = journal\u30a2\u30d7\u30ea\u304c\u30a6\u30a3\u30f3\u30c9\u30a6\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\u3002{ \"\\u000a\" }{ $reason }\n\nk95 = journal\u30a2\u30d7\u30ea\u304c\u30a6\u30a3\u30f3\u30c9\u30a6\u3092\u958b\u3051\u307e\u305b\u3093\u3067\u3057\u305f\u3002journal\u30a2\u30d7\u30ea\u3092\u518d\u8d77\u52d5\u3057\u3066\u3001\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk96 = \u72b6\u614b\n\nk97 = \u5b9f\u884c\u4e2d\n\nk98 = \u3053\u306e\u30a2\u30d7\u30ea\u306f\u3053\u306ePC\u4e0a\u3067\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u5b9f\u884c\u3057\u7d9a\u3051\u307e\u3059\u3002\u30b8\u30e3\u30fc\u30ca\u30eb\u81ea\u4f53\u306f\u30d6\u30e9\u30a6\u30b6\u3067\u958b\u304d\u307e\u3059\u3002\n\nk99 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u6982\u8981\n\nk100 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u898b\u3064\u304b\u308a\u307e\u3057\u305f\n\nk101 = \u6700\u5f8c\u306b\u78ba\u8a8d: { $relative }\n\nk102 = \u6700\u5f8c\u306b\u78ba\u8a8d\u3057\u305f\u65e5\u6642: \u305f\u3063\u305f\u4eca\n\nk103 = \u6700\u5f8c\u306b\u78ba\u8a8d\u3057\u305f\u65e5\u6642: \u305f\u3063\u305f\u4eca \u00b7 \u30da\u30a2\u30ea\u30f3\u30b0\u65e5: { $date }\n\nk104 = \u6700\u5f8c\u306b\u78ba\u8a8d\u3057\u305f\u65e5\u6642: { $relative } \u00b7 \u30da\u30a2\u30ea\u30f3\u30b0\u65e5: { $date }\n\nk105 = \u6700\u5f8c\u306b\u78ba\u8a8d\u3057\u305f\u65e5\u6642: \u4e0d\u660e\n\nk106 = \u6700\u5f8c\u306b\u78ba\u8a8d\u3057\u305f\u65e5\u6642: \u4e0d\u660e \u00b7 \u30da\u30a2\u30ea\u30f3\u30b0\u65e5: { $date }\n\nk107 = \u30c7\u30d0\u30a4\u30b9\u3092\u30da\u30a2\u30ea\u30f3\u30b0\u3059\u308b\u306b\u306f\u3001\u65b0\u3057\u3044\u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u3092\u958b\u3044\u3066\u304f\u3060\u3055\u3044\u3002\n\nk108 = \u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u306e\u6709\u52b9\u671f\u9650\u304c\u5207\u308c\u307e\u3057\u305f\n\nk109 = \u5834\u6240\n\nk110 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u5909\u66f4\u3059\u308b\u306b\u306f\u3001solstone\u30a2\u30d7\u30ea\u3067\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u5b8c\u4e86\u3059\u308b\u304b\u3001\u305d\u306e\u624b\u9806\u3092\u30b9\u30ad\u30c3\u30d7\u3057\u3066\u304f\u3060\u3055\u3044\u3002\u30a2\u30d7\u30ea\u306f\u3042\u3068\u3067\u30c7\u30d0\u30a4\u30b9\u753b\u9762\u3067\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\n\nk111 = \u30a2\u30d7\u30ea\u306e\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u30b9\u30ad\u30c3\u30d7\n\nk112 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u304c\u505c\u6b62\u3057\u307e\u3059\u3002\n\nk113 = \u3053\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u3092\u305d\u3053\u3067\u5fa9\u5143\u3059\u308b\u3068\u3001\u65b0\u3057\u3044\u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u305d\u308c\u3092\u5f15\u304d\u7d99\u304e\u3001\u518d\u3073\u30aa\u30f3\u306b\u3059\u308b\u307e\u3067\u3053\u3061\u3089\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u306f\u505c\u6b62\u3057\u307e\u3059\u3002\n\nk114 = \u3053\u306ePC\u4e0a\u306e\u307b\u304b\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\n\nk115 = \u3069\u3061\u3089\u3082\u3057\u308b\u3057\u304c\u540c\u3058\u306a\u306e\u3067\u3001\u30c7\u30d0\u30a4\u30b9\u306f\u5b9f\u884c\u4e2d\u306e\u307b\u3046\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3057\u307e\u3059\u3002\n\nk116 = { $path }\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u3001sol pbc\u304c\u904b\u55b6\u3059\u308b\u3053\u306e\u6697\u53f7\u5316\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u3092\u5171\u6709\u3057\u3066\u304a\u308a\u3001\u5229\u7528\u3067\u304d\u308b\u30b8\u30e3\u30fc\u30ca\u30eb\u306f1\u3064\u3060\u3051\u3067\u3059\u3002\u3053\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u304c\u505c\u6b62\u3057\u305f\u5834\u5408\u306f\u3001\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u753b\u9762\u3067\u518d\u3073\u30aa\u30f3\u306b\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk117 = \u65b0\u3057\u3044\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u59cb\n\nk118 = { $path }\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u505c\u6b62\u3057\u3001\u305d\u306e\u307e\u307e\u5909\u66f4\u3055\u308c\u305a\u306b\u6b8b\u308a\u307e\u3059\u3002\u6b21\u306b\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u304c\u59cb\u307e\u308a\u3001\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u304b\u3089\u5fa9\u5143\u3067\u304d\u307e\u3059\u3002\n\nk119 = \u65b0\u3057\u3044\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u59cb\u3057\u307e\u3059\u304b\uff1f\n\nk120 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u505c\u6b62\u3057\u3001\u5143\u306e\u30d5\u30a9\u30eb\u30c0\u306b\u5909\u66f4\u3055\u308c\u305a\u306b\u6b8b\u308a\u307e\u3059\u3002\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u4e2d\u306b\u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u304b\u3089\u5fa9\u5143\u3067\u304d\u3001\u3053\u3053\u3067\u307e\u305f\u3053\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u623b\u308b\u3053\u3068\u3082\u3067\u304d\u307e\u3059\u3002\n\nk121 = \u5207\u308a\u66ff\u3048\n\nk122 = { $path }\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u505c\u6b62\u3057\u3001\u305d\u306e\u307e\u307e\u5909\u66f4\u3055\u308c\u305a\u306b\u6b8b\u308a\u307e\u3059\u3002\u3053\u3053\u3067\u307e\u305f\u623b\u308c\u307e\u3059\u3002\n\nk123 = { $path }\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u5207\u308a\u66ff\u3048\u307e\u3059\u304b\uff1f\n\nk124 = \u3053\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u5207\u308a\u66ff\u3048\n\nk125 = \u3053\u306ePC\u306b\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u4f5c\u6210\n\nk126 = \u30c0\u30c3\u30b7\u30e5\u30dc\u30fc\u30c9\u306ePIN\u3092\u524a\u9664\n\nk127 = \u8a18\u61b6\u306f\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u6b8b\u308a\u307e\u3059\u3002\u3069\u306e\u30c7\u30d0\u30a4\u30b9\u3067\u3082\u30c0\u30c3\u30b7\u30e5\u30dc\u30fc\u30c9\u306fPIN\u306a\u3057\u3067\u958b\u304f\u3088\u3046\u306b\u306a\u308a\u307e\u3059\u3002\n\nk128 = PIN\u3092\u524a\u9664\n\nk129 = \u30c0\u30c3\u30b7\u30e5\u30dc\u30fc\u30c9\u306ePIN\u3092\u524a\u9664\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk130 = \u30c0\u30c3\u30b7\u30e5\u30dc\u30fc\u30c9\u306ePIN\u306f\u30aa\u30d5\u3067\u3059\u3002\n\nk131 = \u30c0\u30c3\u30b7\u30e5\u30dc\u30fc\u30c9\u306ePIN\u3092\u524a\u9664\u3057\u307e\u3059\u304b\uff1f\n\nk132 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3001\u307e\u3060\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3055\u308c\u3066\u3044\u307e\u305b\u3093\n\nk133 = { $first }\u3001{ $second } \u00b7 { $words }\n\nk134 = \u81ea\u5206\u306e\u00b7\u30b8\u30e3\u30fc\u30ca\u30eb\n\nk135 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u3057\u308b\u3057\u3001\u73fe\u5728\u306f\u5229\u7528\u3067\u304d\u307e\u305b\u3093\n\nk136 = \u3057\u308b\u3057\u00b7\u5229\u7528\u3067\u304d\u307e\u305b\u3093\n\nk137 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3057\u3066\u3044\u307e\u3059\u2026\n\nk138 = journal\u30a2\u30d7\u30ea\u3092\u4fee\u5fa9\u307e\u305f\u306f\u518d\u30a4\u30f3\u30b9\u30c8\u30fc\u30eb\u3057\u3066\u304b\u3089\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u518d\u8d77\u52d5\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk139 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u5bfe\u3057\u3066\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u9589\u3058\u307e\u3059\u304b\uff1f \u4eca\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u7d4c\u7531\u3067\u63a5\u7d9a\u3057\u3066\u3044\u308b\u30c7\u30d0\u30a4\u30b9\u306f\u3059\u3079\u3066\u5207\u65ad\u3055\u308c\u307e\u3059\u3002\n\nk140 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u5bfe\u3057\u3066\u9589\u3058\u308b\n\nk141 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u306f\u9589\u3058\u3066\u3044\u307e\u3059\n\nk142 = \u3053\u306ePC\u4e0a\u306esolstone\u30a2\u30d7\u30ea\u306f\u3001\u5f15\u304d\u7d9a\u304d\u3053\u3053\u304b\u3089\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\u30d7\u30e9\u30a4\u30d9\u30fc\u30c8\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u3092\u30aa\u30f3\u306b\u3059\u308c\u3070\u3001\u307b\u304b\u306e\u30c7\u30d0\u30a4\u30b9\u3082\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\u81ea\u5206\u306e\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u7d4c\u7531\u3067\u30b9\u30de\u30fc\u30c8\u30d5\u30a9\u30f3\u3084\u307b\u304b\u306e\u30b3\u30f3\u30d4\u30e5\u30fc\u30bf\u30fc\u3092\u30da\u30a2\u30ea\u30f3\u30b0\u3059\u308b\u306b\u306f\u3001\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u3044\u3066\u304f\u3060\u3055\u3044\u3002\n\nk143 = \u3053\u306ePC\u4e0a\u306esolstone\u30a2\u30d7\u30ea\u306f\u3001\u5f15\u304d\u7d9a\u304d\u3053\u3053\u304b\u3089\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\u30d7\u30e9\u30a4\u30d9\u30fc\u30c8\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u3092\u30aa\u30f3\u306b\u3059\u308c\u3070\u3001\u307b\u304b\u306e\u30c7\u30d0\u30a4\u30b9\u3082\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\u81ea\u5206\u306e\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u7d4c\u7531\u3067\u30b9\u30de\u30fc\u30c8\u30d5\u30a9\u30f3\u3084\u307b\u304b\u306e\u30b3\u30f3\u30d4\u30e5\u30fc\u30bf\u30fc\u3092\u30da\u30a2\u30ea\u30f3\u30b0\u3059\u308b\u306b\u306f\u3001\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u3044\u3066\u304f\u3060\u3055\u3044\u3002\u305d\u306e\u5f8c\u3001windows\u304cjournal\u306b\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u306e\u4f7f\u7528\u3092\u8a31\u53ef\u3059\u308b\u304b\u3069\u3046\u304b\u5c0b\u306d\u308b\u5834\u5408\u304c\u3042\u308a\u3001\u6a19\u6e96\u30a2\u30ab\u30a6\u30f3\u30c8\u3067\u306f\u7ba1\u7406\u8005\u304c\u8a31\u53ef\u3059\u308b\u5fc5\u8981\u304c\u3042\u308a\u307e\u3059\u3002\n\nk144 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u5bfe\u3057\u3066\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u304f\u304b\u3069\u3046\u304b\u3092\u5909\u66f4\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk145 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u5bfe\u3057\u3066\u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u958b\u3044\u3066\u3044\u308b\u304b\u3069\u3046\u304b\u3092\u78ba\u8a8d\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\n\nk146 = \u4eca\u3001\u30c7\u30d0\u30a4\u30b9\u304b\u3089\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u307e\u305b\u3093\u3002\n\nk147 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u958b\u3044\u3066\u3044\u307e\u3059\n\nk148 = \u300c\u540c\u3058\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u306e\u30a8\u30fc\u30b8\u30a7\u30f3\u30c8\u300d\u304c\u30aa\u30f3\u306e\u9593\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u958b\u3044\u305f\u307e\u307e\u3067\u3059\u3002\n\nk149 = \u300c\u540c\u3058\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u306e\u30a8\u30fc\u30b8\u30a7\u30f3\u30c8\u300d\u304c\u30aa\u30f3\u306e\u9593\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u958b\u3044\u305f\u307e\u307e\u3067\u3059\u3002windows\u306e\u78ba\u8a8d\u304c\u51fa\u306a\u3044\u306e\u306b\u30c7\u30d0\u30a4\u30b9\u304b\u3089\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u306a\u3044\u5834\u5408\u306f\u3001\u4ee5\u524d\u306bwindows\u3067\u9078\u3093\u3060\u8a2d\u5b9a\u304cjournal\u3092\u30d6\u30ed\u30c3\u30af\u3057\u3066\u3044\u308b\u53ef\u80fd\u6027\u304c\u3042\u308a\u307e\u3059\u3002\u7ba1\u7406\u8005\u306fWindows \u30bb\u30ad\u30e5\u30ea\u30c6\u30a3\u306e\u300c\u30d5\u30a1\u30a4\u30a2\u30a6\u30a9\u30fc\u30eb\u3068\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4fdd\u8b77\u300d \u203a \u300c\u30d5\u30a1\u30a4\u30a2\u30a6\u30a9\u30fc\u30eb\u306b\u3088\u308b\u30a2\u30d7\u30ea\u30b1\u30fc\u30b7\u30e7\u30f3\u306e\u8a31\u53ef\u300d\u3067\u8a31\u53ef\u3067\u304d\u307e\u3059\u3002\n\nk150 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u958b\u304f\n\nk151 = \u540c\u3058\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306f\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u3068\u76f4\u63a5\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\n\nk152 = \u540c\u3058\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306f\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u3068\u76f4\u63a5\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002windows\u306e\u78ba\u8a8d\u304c\u51fa\u306a\u3044\u306e\u306b\u30c7\u30d0\u30a4\u30b9\u304b\u3089\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u306a\u3044\u5834\u5408\u306f\u3001\u4ee5\u524d\u306bwindows\u3067\u9078\u3093\u3060\u8a2d\u5b9a\u304cjournal\u3092\u30d6\u30ed\u30c3\u30af\u3057\u3066\u3044\u308b\u53ef\u80fd\u6027\u304c\u3042\u308a\u307e\u3059\u3002\u7ba1\u7406\u8005\u306fWindows \u30bb\u30ad\u30e5\u30ea\u30c6\u30a3\u306e\u300c\u30d5\u30a1\u30a4\u30a2\u30a6\u30a9\u30fc\u30eb\u3068\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4fdd\u8b77\u300d \u203a \u300c\u30d5\u30a1\u30a4\u30a2\u30a6\u30a9\u30fc\u30eb\u306b\u3088\u308b\u30a2\u30d7\u30ea\u30b1\u30fc\u30b7\u30e7\u30f3\u306e\u8a31\u53ef\u300d\u3067\u8a31\u53ef\u3067\u304d\u307e\u3059\u3002\n\nk153 = \u300c\u540c\u3058\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u306e\u30a8\u30fc\u30b8\u30a7\u30f3\u30c8\u300d\u304c\u30aa\u30f3\u306e\u9593\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u958b\u3044\u305f\u307e\u307e\u3067\u3059\u3002\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30a8\u30fc\u30b8\u30a7\u30f3\u30c8\u753b\u9762\u3067\u30aa\u30d5\u306b\u3059\u308b\u3068\u9589\u3058\u307e\u3059\u3002\n\nk154 = \u300c\u540c\u3058\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u306e\u30a8\u30fc\u30b8\u30a7\u30f3\u30c8\u300d\u304c\u30aa\u30f3\u306e\u9593\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u958b\u3044\u305f\u307e\u307e\u3067\u3059\u3002\u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30a8\u30fc\u30b8\u30a7\u30f3\u30c8\u753b\u9762\u3067\u30aa\u30d5\u306b\u3059\u308b\u3068\u9589\u3058\u307e\u3059\u3002windows\u306e\u78ba\u8a8d\u304c\u51fa\u306a\u3044\u306e\u306b\u30c7\u30d0\u30a4\u30b9\u304b\u3089\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u306a\u3044\u5834\u5408\u306f\u3001\u4ee5\u524d\u306bwindows\u3067\u9078\u3093\u3060\u8a2d\u5b9a\u304cjournal\u3092\u30d6\u30ed\u30c3\u30af\u3057\u3066\u3044\u308b\u53ef\u80fd\u6027\u304c\u3042\u308a\u307e\u3059\u3002\u7ba1\u7406\u8005\u306fWindows \u30bb\u30ad\u30e5\u30ea\u30c6\u30a3\u306e\u300c\u30d5\u30a1\u30a4\u30a2\u30a6\u30a9\u30fc\u30eb\u3068\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4fdd\u8b77\u300d \u203a \u300c\u30d5\u30a1\u30a4\u30a2\u30a6\u30a9\u30fc\u30eb\u306b\u3088\u308b\u30a2\u30d7\u30ea\u30b1\u30fc\u30b7\u30e7\u30f3\u306e\u8a31\u53ef\u300d\u3067\u8a31\u53ef\u3067\u304d\u307e\u3059\u3002\n\nk155 = \u307e\u3060\u63a5\u7d9a\u3057\u3066\u3044\u307e\u305b\u3093\n\nk156 = \u307e\u3060\u63a5\u7d9a\u3057\u3066\u3044\u307e\u305b\u3093 \u00b7 \u30da\u30a2\u30ea\u30f3\u30b0\u65e5: { $date }\n\nk157 = \u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u753b\u9762\u3092\u958b\u304f\n\nk158 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u30da\u30fc\u30b8\u3092\u958b\u304f\n\nk159 = \u65b0\u3057\u3044\u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u3092\u958b\u304f\n\nk160 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u304f\n\nk161 = try opening the page again\n\nk162 = 1\u53f0\u306e\u30b3\u30f3\u30d4\u30e5\u30fc\u30bf\u30fc\u3067\u540c\u6642\u306b\u5b9f\u884c\u3067\u304d\u308b\u30b8\u30e3\u30fc\u30ca\u30eb\u306f1\u3064\u3060\u3051\u3067\u3001\u3053\u3053\u3067\u306f\u5225\u306e\u30a2\u30ab\u30a6\u30f3\u30c8\u304c\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u5b9f\u884c\u3057\u3066\u3044\u307e\u3059\u3002\u305d\u306e\u30a2\u30ab\u30a6\u30f3\u30c8\u304c\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u505c\u6b62\u3059\u308b\u304b\u30ed\u30b0\u30aa\u30d5\u3059\u308b\u3068\u3001\u81ea\u5206\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u8d77\u52d5\u3067\u304d\u307e\u3059\u3002\n\nk163 = \u3053\u306e\u30b3\u30f3\u30d4\u30e5\u30fc\u30bf\u30fc\u3067\u5225\u306e\u30a2\u30ab\u30a6\u30f3\u30c8\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u5b9f\u884c\u4e2d\u3067\u3059\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \u3053\u306ePC\u4e0a\u306esolstone\u30a2\u30d7\u30ea\u3092\u30da\u30a2\u30ea\u30f3\u30b0\n\nk166 = \u5b8c\u4e86\n\nk167 = \u300c{ $label }\u300d\u304b\u3089\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u308b\u3088\u3046\u306b\u306a\u308a\u307e\u3057\u305f\n\nk168 = \u65b0\u3057\u3044\u30c7\u30d0\u30a4\u30b9\u304b\u3089\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u308b\u3088\u3046\u306b\u306a\u308a\u307e\u3057\u305f\n\nk169 = \u305d\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u540c\u3058\u3057\u308b\u3057\u304c\u8868\u793a\u3055\u308c\u3066\u3044\u308b\u3053\u3068\u3092\u78ba\u8a8d\u3057\u3066\u304b\u3089\u3001\u305d\u3061\u3089\u3067\u7b54\u3048\u3066\u304f\u3060\u3055\u3044\u3002\u30da\u30a2\u30ea\u30f3\u30b0\u3057\u305f\u899a\u3048\u304c\u3042\u308a\u307e\u305b\u3093\u304b\uff1f\n\nk170 = \u305d\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u540c\u3058\u3057\u308b\u3057\u304c\u8868\u793a\u3055\u308c\u3066\u3044\u308b\u3053\u3068\u3092\u78ba\u8a8d\u3057\u3066\u304b\u3089\u3001\u305d\u3061\u3089\u3067\u7b54\u3048\u3066\u304f\u3060\u3055\u3044\u3002\u305d\u306e\u30c7\u30d0\u30a4\u30b9\u306f\u3069\u3053\u304b\u3089\u3067\u3082\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u307e\u3059\u3002\u30da\u30a2\u30ea\u30f3\u30b0\u3057\u305f\u899a\u3048\u304c\u3042\u308a\u307e\u305b\u3093\u304b\uff1f\n\nk171 = solstone\u30a2\u30d7\u30ea\u304c\u5c0b\u306d\u305f\u5834\u5408\u306f\u3001\u540c\u3058\u3057\u308b\u3057\u304c\u8868\u793a\u3055\u308c\u3066\u3044\u308b\u3053\u3068\u3092\u78ba\u8a8d\u3057\u3066\u304b\u3089\u3001\u305d\u3061\u3089\u3067\u7b54\u3048\u3066\u304f\u3060\u3055\u3044\u3002\u30da\u30a2\u30ea\u30f3\u30b0\u3057\u305f\u899a\u3048\u304c\u3042\u308a\u307e\u305b\u3093\u304b\uff1f\n\nk172 = \u3053\u306e\u30c7\u30d0\u30a4\u30b9\u306e\u30da\u30a2\u30ea\u30f3\u30b0\u3092\u89e3\u9664\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u8a66\u3059\u304b\u3001\u30c7\u30d0\u30a4\u30b9\u753b\u9762\u304b\u3089\u5916\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk173 = \u30da\u30a2\u30ea\u30f3\u30b0\u3092\u89e3\u9664\u3057\u307e\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u30da\u30a2\u30ea\u30f3\u30b0\u3059\u308b\u307e\u3067\u3001\u3053\u306e\u30c7\u30d0\u30a4\u30b9\u306f\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u63a5\u7d9a\u3067\u304d\u307e\u305b\u3093\u3002\n\nk174 = \u3053\u306e\u30c7\u30d0\u30a4\u30b9\u306e\u30da\u30a2\u30ea\u30f3\u30b0\u3092\u89e3\u9664\n\nk175 = \u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u5bfe\u3057\u3066\u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u9589\u3058\u3066\u3044\u308b\u305f\u3081\u3001\u307b\u304b\u306e\u30c7\u30d0\u30a4\u30b9\u306f\u307e\u3060\u76f4\u63a5\u63a5\u7d9a\u3067\u304d\u307e\u305b\u3093\u3002\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u4e0a\u306e\u30c7\u30d0\u30a4\u30b9\u306b\u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u958b\u304f\u304b\u3001\u3069\u3053\u304b\u3089\u3067\u3082\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u308b\u3088\u3046\u306b\u30d7\u30e9\u30a4\u30d9\u30fc\u30c8\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u3092\u30aa\u30f3\u306b\u3057\u3066\u304f\u3060\u3055\u3044\u3002\u3053\u306ePC\u4e0a\u306esolstone\u30a2\u30d7\u30ea\u306f\u305d\u306e\u307e\u307e\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\n\nk176 = \u30da\u30a2\u30ea\u30f3\u30b0\u30b3\u30fc\u30c9\n\nk177 = \u30da\u30a2\u30ea\u30f3\u30b0\u3092\u958b\u59cb\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\n\nk178 = \u8ffd\u52a0\u3059\u308b\u30c7\u30d0\u30a4\u30b9\u3067\u3053\u306e\u30b3\u30fc\u30c9\u3092\u8aad\u307f\u53d6\u308b\u304b\u3001\u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u3092\u958b\u3044\u3066\u304f\u3060\u3055\u3044\u3002\n\nk179 = \u30da\u30a2\u30ea\u30f3\u30b0\u3092\u958b\u59cb\u3057\u3066\u3044\u307e\u3059\u2026\n\nk180 = \u3053\u306e\u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u306f\u3001\u3053\u306ePC\u4e0a\u306esolstone\u30a2\u30d7\u30ea\u3067\u306e\u307f\u4f7f\u3048\u307e\u3059\u3002\u30b3\u30d4\u30fc\u6e08\u307f\u306a\u306e\u3067\u3001solstone\u30a2\u30d7\u30ea\u306b\u8cbc\u308a\u4ed8\u3051\u3066\u30da\u30a2\u30ea\u30f3\u30b0\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk181 = \u3053\u306e\u30da\u30a2\u30ea\u30f3\u30b0\u30ea\u30f3\u30af\u306f\u3001\u3053\u306ePC\u4e0a\u306esolstone\u30a2\u30d7\u30ea\u3067\u306e\u307f\u4f7f\u3048\u307e\u3059\u3002\u30b3\u30d4\u30fc\u3057\u3066\u3001solstone\u30a2\u30d7\u30ea\u306b\u8cbc\u308a\u4ed8\u3051\u3066\u30da\u30a2\u30ea\u30f3\u30b0\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk182 = \u30d0\u30c3\u30af\u30a2\u30c3\u30d7\n\nk183 = \u30c7\u30d0\u30a4\u30b9\n\nk184 = \u30db\u30fc\u30e0\n\nk185 = \u5834\u6240\n\nk186 = \u5b9f\u884c\u72b6\u614b\n\nk187 = \u8d77\u52d5\n\nk188 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\n\nk189 = \u307b\u304b\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\n\nk190 = journal\u3092\u7d42\u4e86\n\nk191 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u505c\u6b62\u3057\u3066\u3044\u307e\u3059\u2026\n\nk192 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3067\u30d7\u30e9\u30a4\u30d9\u30fc\u30c8\u30cd\u30c3\u30c8\u30ef\u30fc\u30af\u3092\u30aa\u30f3\u306b\u3059\u308b \u2192\n\nk193 = \u5916\u3059\n\nk194 = { $name }\u306f\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u30a2\u30af\u30bb\u30b9\u3067\u304d\u306a\u304f\u306a\u308a\u307e\u3059\u3002\u3042\u3068\u3067\u307e\u305f\u30da\u30a2\u30ea\u30f3\u30b0\u3067\u304d\u307e\u3059\u3002\n\nk195 = \u3053\u306e\u30c7\u30d0\u30a4\u30b9\u3092\u5916\u305b\u307e\u305b\u3093\u3067\u3057\u305f\n\nk196 = { $name }\u3092\u5916\u3057\u307e\u3059\u304b\uff1f\n\nk197 = \u518d\u8d77\u52d5\n\nk198 = \u5b9f\u884c\u72b6\u614b \u2192\n\nk199 = solstone\u30a2\u30d7\u30ea\n\nk200 = \u3053\u306ePC\u3067\u5b9f\u884c\u3055\u308c\u307e\u3059\u3002\u30de\u30a4\u30af\u3001\u753b\u9762\u3001\u30b3\u30f3\u30d4\u30e5\u30fc\u30bf\u30fc\u306e\u97f3\u306f\u3001\u305d\u308c\u305e\u308c\u30aa\u30f3\u306b\u3059\u308b\u307e\u3067\u30aa\u30d5\u306e\u307e\u307e\u3067\u3059\u3002\n\nk201 = \u30b8\u30e3\u30fc\u30ca\u30eb\n\nk202 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3059\u308b\u5185\u5bb9\n\nk203 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u30d5\u30a9\u30eb\u30c0\n\nk204 = \u3053\u306e\u30d5\u30a9\u30eb\u30c0\u306f\u3053\u306ePC\u4e0a\u306e\u5225\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u3068\u91cd\u306a\u3063\u3066\u3044\u307e\u3059\u3002\u5225\u306e\u30d5\u30a9\u30eb\u30c0\u3092\u9078\u3093\u3067\u304f\u3060\u3055\u3044\u3002\n\nk205 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u4fdd\u7ba1\u3059\u308b\u3082\u306e\u306f\u3001\u3059\u3079\u3066\u3053\u306ePC\u4e0a\u306e\u3053\u306e\u30d5\u30a9\u30eb\u30c0\u306b\u3068\u3069\u307e\u308a\u307e\u3059\u3002\n\nk206 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u5834\u6240\n\nk207 = { $path }\u306e\u30b8\u30e3\u30fc\u30ca\u30eb\u306b\u623b\u308b\n\nk208 = \u30b8\u30e3\u30fc\u30ca\u30eb\n\nk209 = \u3053\u306ePC\u4e0a\u306b\u3042\u308a\u3001\u305d\u3053\u306b\u5165\u3063\u305f\u3082\u306e\u3092\u3059\u3079\u3066\u4fdd\u7ba1\u3057\u307e\u3059\u3002\n\nk210 = \u30e2\u30c7\u30eb\u3078\u306e\u30ea\u30af\u30a8\u30b9\u30c8\u306f\u3053\u306ePC\u306e\u5916\u306b\u51fa\u307e\u305b\u3093\u3002\u7d9a\u3051\u308b\u3068\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u304c\u59cb\u307e\u308a\u307e\u3059\u3002\n\nk211 = \u540d\u524d\u306f\u30d7\u30ec\u30fc\u30f3\u30c6\u30ad\u30b9\u30c8\u3067\u5165\u529b\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk212 = \u30d5\u30a1\u30a4\u30eb\u30d1\u30b9\u3067\u306f\u306a\u304f\u540d\u524d\u3092\u5165\u529b\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk213 = \u4e00\u822c\u7684\u306a\u30e9\u30d9\u30eb\u3067\u306f\u306a\u304f\u3001\u3075\u3060\u3093\u547c\u3070\u308c\u3066\u3044\u308b\u540d\u524d\u3092\u5165\u529b\u3057\u3066\u304f\u3060\u3055\u3044\u3002\u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u307b\u304b\u306e\u4eba\u3068\u533a\u5225\u3059\u308b\u305f\u3081\u306b\u4f7f\u3044\u307e\u3059\u3002\n\nk214 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3067\u4f7f\u3046\u540d\u524d\u3092\u5165\u529b\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk215 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u3053\u306e\u540d\u524d\u3092\u8981\u7d04\u3068\u6587\u5b57\u8d77\u3053\u3057\u306b\u4f7f\u3044\u3001\u3069\u306e\u58f0\u304c\u81ea\u5206\u306e\u58f0\u304b\u3092\u898b\u5206\u3051\u308b\u305f\u3081\u306b\u3082\u4f7f\u3044\u307e\u3059\u3002\u8a2d\u5b9a\u304b\u3089\u3044\u3064\u3067\u3082\u5909\u66f4\u3067\u304d\u307e\u3059\u3002\n\nk216 = \u540d\u524d\n\nk217 = \u540d\u3001\u307e\u305f\u306f\u3075\u3060\u3093\u547c\u3070\u308c\u3066\u3044\u308b\u540d\u524d\n\nk218 = \u3053\u306ePC\u4e0a\n\nk219 = \u30d0\u30c3\u30af\u30a2\u30c3\u30d7\u304b\u3089\u5fa9\u5143\n\nk220 = \u3053\u306ePC\u306b\u30b5\u30a4\u30f3\u30a4\u30f3\u3057\u305f\u3042\u3068\u81ea\u52d5\u3067\u8d77\u52d5\u3057\u307e\u3059\u3002\n\nk221 = \u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3092\u958b\u59cb\n\nk222 = \u624b\u9806{ $n }/8\n\nk223 = \u5b8c\u4e86\u3059\u308b\u524d\u306b\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u304c\u505c\u6b62\u3057\u307e\u3057\u305f\u3002\n\nk224 = 1\u5206\u307b\u3069\u304b\u304b\u308b\u5834\u5408\u304c\u3042\u308a\u307e\u3059\u3002\n\nk225 = \u3069\u308c\u3092\u9078\u3093\u3067\u3082\u3001\u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u3053\u306ePC\u4e0a\u306b\u3068\u3069\u307e\u308a\u307e\u3059\u3002\u3053\u3053\u3067\u6c7a\u3081\u308b\u306e\u306f\u601d\u8003\u3092\u884c\u3046\u5834\u6240\u3060\u3051\u3067\u3059\u3002\n\nk226 = \u601d\u8003\n\nk227 = \u30b8\u30e3\u30fc\u30ca\u30eb\u304c\u4fdd\u7ba1\u3057\u3066\u3044\u308b\u3082\u306e\u3092\u7406\u89e3\u3059\u308b\u306e\u306b\u5f79\u7acb\u3061\u307e\u3059\u3002\u3069\u3053\u3067\u5b9f\u884c\u3059\u308b\u304b\u306f\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u4e2d\u304b\u3042\u3068\u3067\u9078\u3073\u307e\u3059\u3002\n\nk228 = \u601d\u8003\u306f\u3069\u3053\u3067\u884c\u3044\u307e\u3059\u304b\uff1f\n\nk229 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3057\u3066\u3044\u307e\u3059\n\nk230 = \u30a8\u30af\u30b9\u30d7\u30ed\u30fc\u30e9\u30fc\u3067\u8868\u793a\n\nk231 = \u30b5\u30a4\u30f3\u30a4\u30f3\u6642\u306e\u8d77\u52d5\u306b\u5931\u6557\u3057\u307e\u3057\u305f\n\nk232 = { $i18nCategory ->\n   *[other] { NUMBER($quantity, useGrouping: 0) }\u30d0\u30a4\u30c8\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \u8d77\u52d5\n\nk238 = \u30b5\u30a4\u30f3\u30a4\u30f3\u6642\u306bjournal\u3092\u8d77\u52d5\n\nk239 = \u8d77\u52d5\n\nk240 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306e\u72b6\u614b\u3092\u8aad\u307f\u53d6\u308c\u307e\u305b\u3093\u3067\u3057\u305f\n\nk241 = \u30e2\u30c7\u30eb\u3092\u30bb\u30c3\u30c8\u30a2\u30c3\u30d7\u3057\u3066\u3044\u307e\u3059\n\nk242 = \u3053\u306ePC\u3092\u78ba\u8a8d\u3057\u3066\u3044\u307e\u3059\n\nk243 = \u30e2\u30c7\u30eb\u3092\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3057\u3066\u3044\u307e\u3059\n\nk244 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u6e96\u5099\u3057\u3066\u3044\u307e\u3059\n\nk245 = \u30b8\u30e3\u30fc\u30ca\u30eb\u3092\u8d77\u52d5\u3057\u3066\u3044\u307e\u3059\n\nk246 = \u505c\u6b62\n\nk247 = journal\n\nk248 = \u518d\u8a66\u884c\n\nk249 = \u4e0d\u660e\n\nk250 = \u540d\u524d\u306e\u306a\u3044\u30c7\u30d0\u30a4\u30b9\n\nk251 = \u305d\u306e\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u64cd\u4f5c\u3092\u5b8c\u4e86\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk252 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u81ea\u52d5\u3067\u78ba\u8a8d\n\nk253 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u30d0\u30c3\u30af\u30b0\u30e9\u30a6\u30f3\u30c9\u3067\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\n\nk254 = \u81ea\u52d5\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\n\nk255 = \u3053\u306e\u63a5\u7d9a\u3067\u8a31\u53ef\u3055\u308c\u308b\u3068\u304d\u3001journal\u30a2\u30d7\u30ea\u304c\u30d0\u30c3\u30af\u30b0\u30e9\u30a6\u30f3\u30c9\u3067\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3057\u307e\u3059\u3002\n\nk256 = \u30d0\u30fc\u30b8\u30e7\u30f3{ $target }\u304c\u5229\u7528\u3067\u304d\u307e\u3059\n\nk257 = \u3082\u3046\u4e00\u5ea6\u78ba\u8a8d\n\nk258 = \u4eca\u3059\u3050\u78ba\u8a8d\n\nk259 = \u78ba\u8a8d\u3057\u3066\u3044\u307e\u3059\u2026\n\nk260 = \u30d0\u30fc\u30b8\u30e7\u30f3{ $downloaded }\u306f\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u3067\u3059\u3002\u65b0\u3057\u3044\u30d0\u30fc\u30b8\u30e7\u30f3\u3092\u78ba\u8a8d\u3057\u3066\u3044\u307e\u3059\u2026\n\nk261 = \u6bce\u65e5\n\nk262 = \u3053\u306e\u63a5\u7d9a\u306f\u5f93\u91cf\u5236\u8ab2\u91d1\u63a5\u7d9a\u306e\u305f\u3081\u3001\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u306f\u5f85\u6a5f\u4e2d\u3067\u3059\u3002\n\nk263 = \u3053\u306e\u63a5\u7d9a\u306f\u30d0\u30c3\u30af\u30b0\u30e9\u30a6\u30f3\u30c9\u3067\u306e\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3092\u8a31\u53ef\u3057\u3066\u3044\u306a\u3044\u305f\u3081\u3001\u5f85\u6a5f\u4e2d\u3067\u3059\u3002\n\nk264 = \u3053\u306e\u63a5\u7d9a\u306f\u30ed\u30fc\u30df\u30f3\u30b0\u4e2d\u306e\u305f\u3081\u3001\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u306f\u5f85\u6a5f\u4e2d\u3067\u3059\u3002\n\nk265 = \u3053\u306e\u63a5\u7d9a\u304c\u30d0\u30c3\u30af\u30b0\u30e9\u30a6\u30f3\u30c9\u3067\u306e\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3092\u8a31\u53ef\u3059\u308b\u304b\u4e0d\u660e\u306a\u305f\u3081\u3001\u5f85\u6a5f\u4e2d\u3067\u3059\u3002\n\nk266 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\n\nk267 = \u65b0\u3057\u3044\u30d0\u30fc\u30b8\u30e7\u30f3\u306e\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u304c\u5b8c\u4e86\u3059\u308b\u307e\u3067\u3001\u30d0\u30fc\u30b8\u30e7\u30f3{ $downloaded }\u306f\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u306e\u307e\u307e\u6b8b\u308a\u307e\u3059\u3002\n\nk268 = { $target }\u3092\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3057\u3066\u3044\u307e\u3059\n\nk269 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u78ba\u8a8d\u3092\u5b8c\u4e86\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\n\nk270 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u78ba\u8a8d\u3092\u5b8c\u4e86\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u306e\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u306f\u6b8b\u3063\u3066\u3044\u307e\u3059\u3002\n\nk271 = \u78ba\u8a8d\u306b\u5931\u6557\u3057\u307e\u3057\u305f\n\nk272 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u304c\u5b8c\u4e86\u3057\u307e\u305b\u3093\u3067\u3057\u305f\u3002\n\nk273 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u304c\u5b8c\u4e86\u3057\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u30d0\u30fc\u30b8\u30e7\u30f3{ $downloaded }\u306f\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u306e\u307e\u307e\u6b8b\u3063\u3066\u3044\u307e\u3059\u3002\n\nk274 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u306b\u5931\u6557\u3057\u307e\u3057\u305f\n\nk275 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u306e\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u306f\u6b8b\u3063\u3066\u3044\u307e\u3059\u3002\u6b21\u306bjournal\u30a2\u30d7\u30ea\u3092\u8d77\u52d5\u3057\u305f\u3068\u304d\u306b\u30a4\u30f3\u30b9\u30c8\u30fc\u30eb\u3055\u308c\u307e\u3059\u3002\n\nk276 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u306e\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u306f\u3082\u3046\u5229\u7528\u3067\u304d\u307e\u305b\u3093\u3002\u3082\u3046\u4e00\u5ea6\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u78ba\u8a8d\u3057\u3066\u304f\u3060\u3055\u3044\u3002\n\nk277 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u304c\u5b8c\u4e86\u3057\u307e\u305b\u3093\u3067\u3057\u305f\n\nk278 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u958b\u59cb\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u306e\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u306f\u6b8b\u3063\u3066\u3044\u307e\u3059\u3002\n\nk279 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u958b\u59cb\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\n\nk280 = journal { $version }\n\nk281 = \u983b\u5ea6\n\nk282 = \u4eca\u3059\u3050\u30a4\u30f3\u30b9\u30c8\u30fc\u30eb\n\nk283 = journal\u30a2\u30d7\u30ea\u304c\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u9069\u7528\u3057\u3066\u3044\u307e\u3059\u3002\n\nk284 = { $downloaded }\u3092\u30a4\u30f3\u30b9\u30c8\u30fc\u30eb\u3057\u3066\u3044\u307e\u3059\n\nk285 = \u305f\u3063\u305f\u4eca\n\nk286 = \u6700\u7d42\u78ba\u8a8d: { $relative }\n\nk287 = \u6bce\u6708\n\nk288 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u306f\u307e\u3060\u78ba\u8a8d\u3057\u3066\u3044\u307e\u305b\u3093\n\nk289 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u8a2d\u5b9a\u3092\u4fdd\u5b58\u3067\u304d\u307e\u305b\u3093\u3067\u3057\u305f\u3002\u30a2\u30d7\u30ea\u306e\u8a2d\u5b9a\u30d5\u30a1\u30a4\u30eb\u3092\u78ba\u8a8d\u3057\u3066\u3001\u3082\u3046\u4e00\u5ea6\u304a\u8a66\u3057\u304f\u3060\u3055\u3044\u3002\n\nk290 = \u5229\u7528\u72b6\u6cc1\u30c7\u30fc\u30bf\u306f\u9001\u4fe1\u3055\u308c\u307e\u305b\u3093\u3002\u78ba\u8a8d\u6642\u306b\u306f\u30d0\u30fc\u30b8\u30e7\u30f3\u4e00\u89a7\u3092\u53d6\u5f97\u3057\u307e\u3059\u3002\u30d0\u30c3\u30af\u30b0\u30e9\u30a6\u30f3\u30c9\u3067\u306e\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u306f\u3001\u5236\u9650\u306e\u306a\u3044\u63a5\u7d9a\u3067\u306e\u307f\u5b9f\u884c\u3055\u308c\u307e\u3059\u3002\n\nk291 = \u30d0\u30fc\u30b8\u30e7\u30f3{ $downloaded }\u306f\u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u6e08\u307f\u3067\u3059\u3002\u6b21\u306bjournal\u30a2\u30d7\u30ea\u3092\u8d77\u52d5\u3057\u305f\u3068\u304d\u306b\u30a4\u30f3\u30b9\u30c8\u30fc\u30eb\u3055\u308c\u307e\u3059\u3002\n\nk292 = \u78ba\u8a8d\u3092\u518d\u8a66\u884c\n\nk293 = \u30c0\u30a6\u30f3\u30ed\u30fc\u30c9\u3092\u518d\u8a66\u884c\n\nk294 = \u3053\u306e\u30d3\u30eb\u30c9\u3067\u306f\u81ea\u52d5\u3067\u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u3092\u78ba\u8a8d\u3067\u304d\u307e\u305b\u3093\u3002\n\nk295 = \u30a2\u30c3\u30d7\u30c7\u30fc\u30c8\u306f\u5229\u7528\u3067\u304d\u307e\u305b\u3093\n\nk296 = \u30b8\u30e3\u30fc\u30ca\u30eb\u306f\u6700\u65b0\u30d0\u30fc\u30b8\u30e7\u30f3\u3067\u3059\n\nk297 = \u6bce\u9031\n\nk298 = \u8d77\u304d\u305f\u3053\u3068\n\nk299 = \u30c7\u30d0\u30a4\u30b9\n\n",
"ko": "k0 = \uae30\uae30 \ud398\uc5b4\ub9c1\n\nk1 = \ud130\ubbf8\ub110 \uc5f4\uae30\n\nk2 = \uc544\ubb34\uac83\ub3c4 \uc62e\uae30\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4. \ub0b4 \uc800\ub110\uc740 \ub298 \uc5ec\uae30\uc5d0 \uc788\uc5c8\uc2b5\ub2c8\ub2e4.\n\nk3 = \ubc31\uc5c5\uc740 \ub0b4 \uc800\ub110\uc744 \uc548\uc804\ud558\uac8c \uc9c0\ud0b5\ub2c8\ub2e4. \ub0b4 \uc800\ub110\uc5d0\uc11c \ubc31\uc5c5\uc744 \uc124\uc815\ud558\uc138\uc694.\n\nk4 = \ubc31\uc5c5\n\nk5 = solstone\n\nk6 = \ube0c\ub77c\uc6b0\uc800\uac00 \uc5f4\ub9ac\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4.\n\nk7 = \ub9c8\uce58\uba74 \uc774 \ucc3d\uc774 \ub2e4\uc74c \ub2e8\uacc4\ub85c \ub118\uc5b4\uac11\ub2c8\ub2e4.\n\nk8 = \ube0c\ub77c\uc6b0\uc800\uc5d0\uc11c \ucd08\uae30 \uc124\uc815 \ub9c8\uce58\uae30\n\nk9 = \ucde8\uc18c\n\nk10 = \uc120\ud0dd\n\nk11 = \ub2eb\uae30\n\nk12 = \ub0b4 \uc800\ub110\uc785\ub2c8\ub2e4\n\nk13 = \uacc4\uc18d\n\nk14 = solstone \uc571\uc5d0\uc11c \uacc4\uc18d\n\nk15 = \ubcf5\uc0ac\ub428 \u2713\n\nk16 = \ubcf5\uc0ac\ub428\n\nk17 = \ubcf5\uc0ac\n\nk18 = \ubcf5\uc0ac\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ud14d\uc2a4\ud2b8\ub97c \uc120\ud0dd\ud55c \ub2e4\uc74c \ubcf5\uc0ac\ud558\uc138\uc694.\n\nk19 = \ud398\uc5b4\ub9c1 \ub9c1\ud06c \ubcf5\uc0ac\n\nk20 = \ub9cc\ub8cc\uae4c\uc9c0 { $time }\n\nk21 = \uae30\uae30\ub97c \ud398\uc5b4\ub9c1\ud558\uba74 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ub429\ub2c8\ub2e4.\n\nk22 = \uc544\uc9c1 \uae30\uae30 \uc5c6\uc74c\n\nk23 = \uae30\uae30\ub97c \ubd88\ub7ec\uc624\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk24 = \uae30\uae30\ub97c \ubd88\ub7ec\uc624\ub294 \uc911\u2026\n\nk25 = \uc800\ub110\uc744 \uc2dc\uc791\ud55c \ub2e4\uc74c \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk26 = \ub0b4 \uc800\ub110\uc774 \uc2e4\ud589 \uc911\uc774 \uc544\ub2d8\n\nk27 = \ub2e4\ub978 \uc800\ub110\n\nk28 = \uae30\uae30\n\nk29 = \ub514\uc2a4\ud06c \uc0ac\uc6a9\ub7c9\n\nk30 = \uc2e4\ud589 \uc911\uc774 \uc544\ub2d8\n\nk31 = \uc2e4\ud589 \uc911\uc774 \uc544\ub2d8\n\nk32 = \uc2e4\ud589 \uc911\n\nk33 = \uc2dc\uc791 \uc911\u2026\n\nk34 = \uc911\uc9c0\ub428\n\nk35 = \uc911\uc9c0 \uc911\u2026\n\nk36 = windows\uc6a9 solstone \uc571 \ub2e4\uc6b4\ub85c\ub4dc\n\nk37 = { $total } \uc911 { $done }\n\nk38 = task_installed \uac12\uc740 \ubd88\ub9b0\uc774\uc5b4\uc57c \ud569\ub2c8\ub2e4\n\nk39 = \uc800\ub110\uc774 \uc774\uc720\ub97c \uc54c\ub9ac\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4\n\nk40 = { \"solstone journal\" } \uba85\ub839\uc744 \uc2e4\ud589\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4: { $error }\n\nk41 = journal \uba85\ub839\uc744 \uc2e4\ud589\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk42 = \uadf8 \ub2e4\uc6b4\ub85c\ub4dc\ub294 \ud654\uba74\uc5d0 \ud45c\uc2dc\ub41c \ub2e4\uc6b4\ub85c\ub4dc\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk43 = \uc54c \uc218 \uc5c6\ub294 \ud750\ub984 \uc694\uccad: { $intent }\n\nk44 = \uadf8 \ud3f4\ub354\uac00 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk45 = \ud3f4\ub354 \uc120\ud0dd \ucc3d\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk46 = \ub0b4 \uc800\ub110\uc744 \ub458 \uacf3\uc744 \uc120\ud0dd\ud558\uc138\uc694\n\nk47 = solstone \uc571\uc5d0\uc11c \uc774\ubbf8 \ucd08\uae30 \uc124\uc815\uc774 \uc2dc\uc791\ub418\uc5c8\uc2b5\ub2c8\ub2e4. \uc571\uc744 \uc5f4\uc5b4 \ub9c8\uce58\uc138\uc694.\n\nk48 = \uc571 \ucd08\uae30 \uc124\uc815\uc744 \uac74\ub108\ub6f0\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \uc800\ub110 \uc571\uc744 \uc885\ub8cc\ud588\ub2e4\uac00 \ub2e4\uc2dc \uc5f4\uc5b4 \ucd08\uae30 \uc124\uc815\uc744 \ud655\uc778\ud558\uc138\uc694.\n\nk49 = solstone \uc571\uc5d0\uc11c \uacc4\uc18d\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk50 = \uc544\uc774\ucf58 \uc774\ubbf8\uc9c0\uac00 \ubc14\uc774\ud2b8\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk51 = \uc544\uc774\ucf58 \uc774\ubbf8\uc9c0\uac00 \ub108\ubb34 \ub9ce\uc2b5\ub2c8\ub2e4\n\nk52 = \uc544\uc774\ucf58 \uc774\ubbf8\uc9c0\uac00 \ud558\ub098\ub3c4 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk53 = \uc544\uc774\ucf58 \uc774\ubbf8\uc9c0\uac00 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk54 = \uc544\uc774\ucf58 \ud06c\uae30\uac00 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk55 = { $side } px \uc544\uc774\ucf58 \uc774\ubbf8\uc9c0\uac00 { $side } px PNG\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk56 = \uc608\uc0c1\ud558\uc9c0 \ubabb\ud55c \uc544\uc774\ucf58 \ud06c\uae30: { $side }\n\nk57 = \uadf8 \uc8fc\uc18c\ub294 \ub0b4 \uc800\ub110\uc758 \uc8fc\uc18c\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk58 = \uc800\ub110\uc774 \uc751\ub2f5\ud558\uc9c0 \uc54a\uc2b5\ub2c8\ub2e4\n\nk59 = \ub0b4 \uc800\ub110\uc758 \uc751\ub2f5: { $status }\n\nk60 = \ub0b4 \uc800\ub110\uc774 \uc608\uc0c1\uacfc \ub2e4\ub974\uac8c \uc751\ub2f5\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk61 = \uadf8 \ud45c\uc2dd\uc740 \ud654\uba74\uc5d0 \ud45c\uc2dc\ub41c \ud45c\uc2dd\uc774 \uc544\ub2d9\ub2c8\ub2e4\n\nk62 = \ub2e4\ub978 \uc791\uc5c5\uc774 \uc774\ubbf8 \uc2e4\ud589 \uc911\uc785\ub2c8\ub2e4. \ub05d\ub0a0 \ub54c\uae4c\uc9c0 \uae30\ub2e4\ub9b0 \ub2e4\uc74c \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk63 = \uadf8 \ud398\uc774\uc9c0\ub294 \uc571\uc5d0\uc11c \uc5ec\ub294 \ud398\uc774\uc9c0\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk64 = \ud398\uc5b4\ub9c1 \ub9c1\ud06c\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk65 = on \ub9e4\uac1c\ubcc0\uc218\uac00 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk66 = \uc800\ub110 \ubaa9\ub85d\uc744 \uc800\uc7a5\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \uc571 \uc124\uc815 \ud30c\uc77c\uc744 \ud655\uc778\ud558\uace0 \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk67 = \uc608\uc0c1\ud558\uc9c0 \ubabb\ud55c \ub9ac\ub514\ub809\uc158 \ub300\uc0c1\n\nk68 = \uc54c \uc218 \uc5c6\ub294 \uc694\uccad: { $command }\n\nk69 = { $method } { $path } \uacbd\ub85c\ub294 \uc571\uc774 \uc0ac\uc6a9\ud558\ub294 \uc800\ub110 \uacbd\ub85c\uac00 \uc544\ub2d9\ub2c8\ub2e4\n\nk70 = \uc774 PC\uc5d0 Microsoft Edge WebView2 \ub7f0\ud0c0\uc784\uc774 \uc5c6\uc2b5\ub2c8\ub2e4. Microsoft\uc5d0\uc11c WebView2 \ub7f0\ud0c0\uc784\uc744 \uc124\uce58\ud55c \ub2e4\uc74c journal \uc571\uc744 \ub2e4\uc2dc \uc5ec\uc138\uc694.\n\nk71 = \uc774 \ube4c\ub4dc\uc5d0\uc11c\ub294 \ub124\uc774\ud2f0\ube0c \ucd08\uae30 \uc124\uc815 \uc791\uc5c5\uc744 \uc0ac\uc6a9\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk72 = \uc800\ub110\uc744 \ubc14\uafb8\uae30 \uc804\uc5d0 solstone \uc571\uc5d0\uc11c \ucd08\uae30 \uc124\uc815\uc744 \ub9c8\uce58\uc138\uc694.\n\nk73 = \uc571 \ucd08\uae30 \uc124\uc815 \uc0c1\ud0dc\ub97c \ud655\uc778\ud558\uc9c0 \ubabb\ud574\uc11c \uc9c0\uae08\uc740 \uc800\ub110\uc744 \ubc14\uafc0 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4. \uc800\ub110 \uc571\uc744 \ub2eb\uc558\ub2e4\uac00 \ub2e4\uc2dc \uc5f4\uc5b4 \ub2e4\uc2dc \ud655\uc778\ud558\uc138\uc694. \uacc4\uc18d \uc7a0\uaca8 \uc788\uc73c\uba74 \uc9c0\uc6d0\ud300\uc5d0 \ubb38\uc758\ud558\uc138\uc694.\n\nk74 = \uc798\ubabb\ub41c \ucd08\uae30 \uc124\uc815 \ubb38\uad6c JSON: { $error }\n\nk75 = \uc774 \ube4c\ub4dc\uc5d0\uc11c\ub294 \ucd08\uae30 \uc124\uc815 \uc21c\uc11c\ub97c \uc0ac\uc6a9\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk76 = \ucd08\uae30 \uc124\uc815\uc744 \uc2dc\uc791\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4: { $error }\n\nk77 = \ucd08\uae30 \uc124\uc815\uc744 \uc2dc\uc791\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk78 = \uc800\ub110\uc758 \ucd08\uae30 \uc124\uc815 \uc0c1\ud0dc\ub97c \uc77d\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk79 = \ucd08\uae30 \uc124\uc815\uc774 \ub05d\ub098\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4\n\nk80 = \ucd08\uae30 \uc124\uc815\uc774 \ub05d\ub098\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4: { $error }\n\nk81 = windows\uc5d0\uc11c { $target } \ud56d\ubaa9\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk82 = \uadf8 \ud3f4\ub354\ub97c \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4.\n\nk83 = \uc2dc\uc791 \uc571 \ubaa9\ub85d\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4(windows \uc624\ub958 { $opened })\n\nk84 = \uc2dc\uc791 \uc571 \ubaa9\ub85d\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk85 = \uc2dc\uc791 \uc571 \ubaa9\ub85d\uc744 \ubcc0\uacbd\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4(windows \uc624\ub958 { $result })\n\nk86 = \uc2dc\uc791 \uc571 \ubaa9\ub85d\uc744 \ubcc0\uacbd\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk87 = \uc800\ub110\uc774 \uc0c1\ud0dc\ub97c \ubcf4\uace0\ud558\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4\n\nk88 = \uc608\uc0c1\ud558\uc9c0 \ubabb\ud55c \uc0c1\ud0dc \uc2a4\ud0a4\ub9c8: { $schema }\n\nk89 = \uc774 \ub2e8\uacc4\ub97c \uc800\uc7a5\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk90 = \ud130\ubbf8\ub110\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4: { $error }\n\nk91 = \ud130\ubbf8\ub110\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk92 = \uc54c \uc218 \uc5c6\ub294 \uc0dd\uac01 \ubc29\uc2dd\n\nk93 = \uc774 \uae30\uae30\uc5d0\uc11c\ub294 \ub85c\uceec \uc0dd\uac01\uc744 \uc0ac\uc6a9\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk94 = \uc800\ub110 \uc571\uc774 \ucc3d\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4.{ \"\\u000a\" }{ $reason }\n\nk95 = \uc800\ub110 \uc571\uc774 \ucc3d\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \uc800\ub110 \uc571\uc744 \ub2e4\uc2dc \uc2dc\uc791\ud55c \ub2e4\uc74c \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk96 = \uc0c1\ud0dc\n\nk97 = \uc2e4\ud589 \uc911\n\nk98 = \uc774 \uc571\uc740 \uc774 PC\uc5d0\uc11c \ub0b4 \uc800\ub110\uc774 \uacc4\uc18d \uc2e4\ud589\ub418\uac8c \ud569\ub2c8\ub2e4. \ub0b4 \uc800\ub110 \uc790\uccb4\ub294 \ube0c\ub77c\uc6b0\uc800\uc5d0\uc11c \uc5f4\ub9bd\ub2c8\ub2e4.\n\nk99 = \ud55c\ub208\uc5d0 \ubcf4\ub294 \ub0b4 \uc800\ub110\n\nk100 = \uc800\ub110\uc744 \ucc3e\uc558\uc2b5\ub2c8\ub2e4\n\nk101 = \ub9c8\uc9c0\ub9c9\uc73c\ub85c \ud655\uc778\ub428: { $relative }\n\nk102 = \ub9c8\uc9c0\ub9c9\uc73c\ub85c \ud655\uc778\ub428: \ubc29\uae08\n\nk103 = \ub9c8\uc9c0\ub9c9\uc73c\ub85c \ud655\uc778\ub428: \ubc29\uae08 \u00b7 \ud398\uc5b4\ub9c1: { $date }\n\nk104 = \ub9c8\uc9c0\ub9c9\uc73c\ub85c \ud655\uc778\ub428: { $relative } \u00b7 \ud398\uc5b4\ub9c1: { $date }\n\nk105 = \ub9c8\uc9c0\ub9c9\uc73c\ub85c \ud655\uc778\ub41c \uc2dc\uac01\uc744 \uc54c \uc218 \uc5c6\uc74c\n\nk106 = \ub9c8\uc9c0\ub9c9\uc73c\ub85c \ud655\uc778\ub41c \uc2dc\uac01\uc744 \uc54c \uc218 \uc5c6\uc74c \u00b7 \ud398\uc5b4\ub9c1: { $date }\n\nk107 = \uae30\uae30\ub97c \ud398\uc5b4\ub9c1\ud558\ub824\uba74 \uc0c8 \ud398\uc5b4\ub9c1 \ub9c1\ud06c\ub97c \uc5ec\uc138\uc694.\n\nk108 = \ud398\uc5b4\ub9c1 \ub9c1\ud06c \ub9cc\ub8cc\ub428\n\nk109 = \uc704\uce58\n\nk110 = \uc800\ub110\uc744 \ubc14\uafb8\ub824\uba74 solstone \uc571\uc5d0\uc11c \ucd08\uae30 \uc124\uc815\uc744 \ub9c8\uce58\uac70\ub098 \uadf8 \ub2e8\uacc4\ub97c \uac74\ub108\ub6f0\uc138\uc694. \uc571\uc740 \ub098\uc911\uc5d0 \uae30\uae30 \ud654\uba74\uc5d0\uc11c \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk111 = \uc571 \ucd08\uae30 \uc124\uc815 \uac74\ub108\ub6f0\uae30\n\nk112 = \ucd08\uae30 \uc124\uc815\uc774 \uc911\uc9c0\ub429\ub2c8\ub2e4.\n\nk113 = \uac70\uae30\uc5d0\uc11c \uc774 \uc800\ub110\uc758 \ubc31\uc5c5\uc744 \ubcf5\uc6d0\ud558\uba74 \uc0c8 \uc800\ub110\uc774 \uadf8 \ubc31\uc5c5\uc744 \ub118\uaca8\ubc1b\uace0, \uc774 \uc800\ub110\uc758 \ubc31\uc5c5\uc740 \ub2e4\uc2dc \ucf24 \ub54c\uae4c\uc9c0 \uc911\uc9c0\ub429\ub2c8\ub2e4.\n\nk114 = \uc774 PC\uc758 \ub2e4\ub978 \uc800\ub110\n\nk115 = \ub458 \ub2e4 \ud45c\uc2dd\uc774 \uac19\uc73c\ubbc0\ub85c \ub0b4 \uae30\uae30\ub294 \uc2e4\ud589 \uc911\uc778 \uc800\ub110\uc5d0 \uc5f0\uacb0\ub429\ub2c8\ub2e4.\n\nk116 = { $path }\uc5d0 \uc788\ub294 \uc800\ub110\uc740 sol pbc\uac00 \uc6b4\uc601\ud558\ub294 \uc774 \uc554\ud638\ud654 \ubc31\uc5c5\uc744 \uacf5\uc720\ud558\uba70, \ub458 \uc911 \ud558\ub098\ub9cc \uc0ac\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \uc774 \uc800\ub110\uc758 \ubc31\uc5c5\uc774 \uc911\uc9c0\ub418\uba74 \ubc31\uc5c5 \ud654\uba74\uc5d0\uc11c \ub2e4\uc2dc \ucf1c\uc138\uc694.\n\nk117 = \uc0c8 \uc800\ub110 \uc2dc\uc791\n\nk118 = { $path }\uc5d0 \uc788\ub294 \ub0b4 \uc800\ub110\uc740 \uc911\uc9c0\ub418\uba70 \ubcc0\uacbd \uc5c6\uc774 \uadf8\uacf3\uc5d0 \ub0a8\uc2b5\ub2c8\ub2e4. \ub2e4\uc74c\uc73c\ub85c \ucd08\uae30 \uc124\uc815\uc774 \uc2dc\uc791\ub418\uba70, \uc774\ub54c \ubc31\uc5c5\uc5d0\uc11c \ubcf5\uc6d0\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk119 = \uc0c8 \uc800\ub110\uc744 \uc2dc\uc791\ud558\uc2dc\uaca0\uc2b5\ub2c8\uae4c?\n\nk120 = \ub0b4 \uc800\ub110\uc740 \uc911\uc9c0\ub418\uba70 \ubcc0\uacbd \uc5c6\uc774 \ud3f4\ub354\uc5d0 \ub0a8\uc2b5\ub2c8\ub2e4. \ucd08\uae30 \uc124\uc815 \uc911\uc5d0 \ubc31\uc5c5\uc5d0\uc11c \ubcf5\uc6d0\ud560 \uc218 \uc788\uace0, \uc5ec\uae30\uc5d0\uc11c \uc774 \uc800\ub110\ub85c \ub3cc\uc544\uc62c \uc218\ub3c4 \uc788\uc2b5\ub2c8\ub2e4.\n\nk121 = \uc804\ud658\n\nk122 = { $path }\uc5d0 \uc788\ub294 \ub0b4 \uc800\ub110\uc740 \uc911\uc9c0\ub418\uba70 \ubcc0\uacbd \uc5c6\uc774 \uadf8\uacf3\uc5d0 \ub0a8\uc2b5\ub2c8\ub2e4. \uc5ec\uae30\uc5d0\uc11c \ub2e4\uc2dc \ub3cc\uc544\uc62c \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk123 = { $path }\uc5d0 \uc788\ub294 \uc800\ub110\ub85c \uc804\ud658\ud558\uc2dc\uaca0\uc2b5\ub2c8\uae4c?\n\nk124 = \uc774 \uc800\ub110\ub85c \uc804\ud658\n\nk125 = \uc774 PC\uc5d0 \ub0b4 \uc800\ub110\uc744 \ub9cc\ub4ed\ub2c8\ub2e4\n\nk126 = \ub300\uc2dc\ubcf4\ub4dc PIN \uc0ad\uc81c\n\nk127 = \uae30\uc5b5\uc740 \ub0b4 \uc800\ub110\uc5d0 \ub0a8\uc2b5\ub2c8\ub2e4. \ubaa8\ub4e0 \uae30\uae30\uc5d0\uc11c \ub300\uc2dc\ubcf4\ub4dc\uac00 PIN \uc5c6\uc774 \uc5f4\ub9bd\ub2c8\ub2e4.\n\nk128 = PIN \uc0ad\uc81c\n\nk129 = \ub300\uc2dc\ubcf4\ub4dc PIN\uc744 \uc0ad\uc81c\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk130 = \ub300\uc2dc\ubcf4\ub4dc PIN\uc774 \uaebc\uc838 \uc788\uc2b5\ub2c8\ub2e4.\n\nk131 = \ub300\uc2dc\ubcf4\ub4dc PIN\uc744 \uc0ad\uc81c\ud558\uc2dc\uaca0\uc2b5\ub2c8\uae4c?\n\nk132 = \ub0b4 \uc800\ub110, \uc544\uc9c1 \uc124\uc815\ub418\uc9c0 \uc54a\uc74c\n\nk133 = { $first }, { $second } \u00b7 { $words }\n\nk134 = \ub0b4\u00b7\uc800\ub110\n\nk135 = \ub0b4 \uc800\ub110\uc758 \ud45c\uc2dd, \uc9c0\uae08\uc740 \uc0ac\uc6a9\ud560 \uc218 \uc5c6\uc74c\n\nk136 = \ud45c\uc2dd\u00b7\uc5c6\uc74c\n\nk137 = \ub2e4\uc6b4\ub85c\ub4dc \uc911\u2026\n\nk138 = \uc800\ub110 \uc571\uc744 \ubcf5\uad6c\ud558\uac70\ub098 \ub2e4\uc2dc \uc124\uce58\ud55c \ub4a4 \ub0b4 \uc800\ub110\uc744 \ub2e4\uc2dc \uc2dc\uc791\ud558\uc138\uc694.\n\nk139 = \ub0b4 \uc800\ub110\uc744 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \ub2eb\uc73c\uc2dc\uaca0\uc2b5\ub2c8\uae4c? \uc9c0\uae08 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\ub97c \ud1b5\ud574 \uc5f0\uacb0\ub41c \ubaa8\ub4e0 \uae30\uae30\uc758 \uc5f0\uacb0\uc774 \ub04a\uae41\ub2c8\ub2e4.\n\nk140 = \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \ub2eb\uae30\n\nk141 = \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \ub2eb\ud600 \uc788\uc74c\n\nk142 = \uc774 PC\uc758 solstone \uc571\uc740 \uacc4\uc18d \uc5ec\uae30\uc5d0\uc11c \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc73c\uba70, \ube44\uacf5\uac1c \ub124\ud2b8\uc6cc\ud06c\uac00 \ucf1c\uc9c0\uba74 \ub2e4\ub978 \uae30\uae30\ub3c4 \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \ud734\ub300\uc804\ud654\ub098 \ub2e4\ub978 \ucef4\ud4e8\ud130\ub97c \ub0b4 \ub124\ud2b8\uc6cc\ud06c\ub97c \ud1b5\ud574 \ud398\uc5b4\ub9c1\ud558\ub824\uba74 \ub0b4 \uc800\ub110\uc744 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc5d0 \uc5ec\uc138\uc694.\n\nk143 = \uc774 PC\uc758 solstone \uc571\uc740 \uacc4\uc18d \uc5ec\uae30\uc5d0\uc11c \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc73c\uba70, \ube44\uacf5\uac1c \ub124\ud2b8\uc6cc\ud06c\uac00 \ucf1c\uc9c0\uba74 \ub2e4\ub978 \uae30\uae30\ub3c4 \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \ud734\ub300\uc804\ud654\ub098 \ub2e4\ub978 \ucef4\ud4e8\ud130\ub97c \ub0b4 \ub124\ud2b8\uc6cc\ud06c\ub97c \ud1b5\ud574 \ud398\uc5b4\ub9c1\ud558\ub824\uba74 \ub0b4 \uc800\ub110\uc744 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc5d0 \uc5ec\uc138\uc694. \uadf8\ub7ec\uba74 windows\uc5d0\uc11c journal \uc571\uc774 \ub124\ud2b8\uc6cc\ud06c\ub97c \uc0ac\uc6a9\ud560 \uc218 \uc788\ub294\uc9c0 \ubb3c\uc744 \uc218 \uc788\uc73c\uba70, \ud45c\uc900 \uacc4\uc815\uc5d0\uc11c\ub294 \uad00\ub9ac\uc790\uac00 \ud5c8\uc6a9\ud574\uc57c \ud569\ub2c8\ub2e4.\n\nk144 = \ub0b4 \uc800\ub110\uc744 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uc5f4\uc9c0 \uc5ec\ubd80\ub97c \ubcc0\uacbd\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk145 = \ub0b4 \uc800\ub110\uc774 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uc5f4\ub824 \uc788\ub294\uc9c0 \ud655\uc778\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4.\n\nk146 = \uc9c0\uae08\uc740 \uae30\uae30\uac00 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4.\n\nk147 = \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uc5f4\ub824 \uc788\uc74c\n\nk148 = \"\ub124\ud2b8\uc6cc\ud06c\uc758 \uc5d0\uc774\uc804\ud2b8\"\uac00 \ucf1c\uc838 \uc788\ub294 \ub3d9\uc548 \ub0b4 \uc800\ub110\uc740 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uacc4\uc18d \uc5f4\ub824 \uc788\uc2b5\ub2c8\ub2e4.\n\nk149 = \"\ub124\ud2b8\uc6cc\ud06c\uc758 \uc5d0\uc774\uc804\ud2b8\"\uac00 \ucf1c\uc838 \uc788\ub294 \ub3d9\uc548 \ub0b4 \uc800\ub110\uc740 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uacc4\uc18d \uc5f4\ub824 \uc788\uc2b5\ub2c8\ub2e4. windows\uac00 \ubb3b\uc9c0 \uc54a\uc558\ub294\ub370\ub3c4 \uae30\uae30\uac00 \uc5ec\uc804\ud788 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc5c6\ub2e4\uba74, \uc774\uc804\uc5d0 windows\uc5d0\uc11c \ud55c \uc120\ud0dd\uc774 journal \uc571\uc744 \ucc28\ub2e8\ud558\uace0 \uc788\uc744 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \uad00\ub9ac\uc790\uac00 Windows \ubcf4\uc548\uc758 \ubc29\ud654\ubcbd \ubc0f \ub124\ud2b8\uc6cc\ud06c \ubcf4\ud638 \u203a \ubc29\ud654\ubcbd\uc744 \ud1b5\ud574 \uc571 \ud5c8\uc6a9\uc5d0\uc11c \ud5c8\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk150 = \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uc5f4\uae30\n\nk151 = \uac19\uc740 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\ub294 \ub0b4 \uc800\ub110\uacfc \uc9c1\uc811 \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk152 = \uac19\uc740 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\ub294 \ub0b4 \uc800\ub110\uacfc \uc9c1\uc811 \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. windows\uac00 \ubb3b\uc9c0 \uc54a\uc558\ub294\ub370\ub3c4 \uae30\uae30\uac00 \uc5ec\uc804\ud788 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc5c6\ub2e4\uba74, \uc774\uc804\uc5d0 windows\uc5d0\uc11c \ud55c \uc120\ud0dd\uc774 journal \uc571\uc744 \ucc28\ub2e8\ud558\uace0 \uc788\uc744 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \uad00\ub9ac\uc790\uac00 Windows \ubcf4\uc548\uc758 \ubc29\ud654\ubcbd \ubc0f \ub124\ud2b8\uc6cc\ud06c \ubcf4\ud638 \u203a \ubc29\ud654\ubcbd\uc744 \ud1b5\ud574 \uc571 \ud5c8\uc6a9\uc5d0\uc11c \ud5c8\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk153 = \"\ub124\ud2b8\uc6cc\ud06c\uc758 \uc5d0\uc774\uc804\ud2b8\"\uac00 \ucf1c\uc838 \uc788\ub294 \ub3d9\uc548 \ub0b4 \uc800\ub110\uc740 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uacc4\uc18d \uc5f4\ub824 \uc788\uc2b5\ub2c8\ub2e4. \ub0b4 \uc800\ub110\uc758 \uc5d0\uc774\uc804\ud2b8 \ud654\uba74\uc5d0\uc11c \uc774 \uc124\uc815\uc744 \ub044\uba74 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \ub2eb\ud799\ub2c8\ub2e4.\n\nk154 = \"\ub124\ud2b8\uc6cc\ud06c\uc758 \uc5d0\uc774\uc804\ud2b8\"\uac00 \ucf1c\uc838 \uc788\ub294 \ub3d9\uc548 \ub0b4 \uc800\ub110\uc740 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uacc4\uc18d \uc5f4\ub824 \uc788\uc2b5\ub2c8\ub2e4. \ub0b4 \uc800\ub110\uc758 \uc5d0\uc774\uc804\ud2b8 \ud654\uba74\uc5d0\uc11c \uc774 \uc124\uc815\uc744 \ub044\uba74 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \ub2eb\ud799\ub2c8\ub2e4. windows\uac00 \ubb3b\uc9c0 \uc54a\uc558\ub294\ub370\ub3c4 \uae30\uae30\uac00 \uc5ec\uc804\ud788 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc5c6\ub2e4\uba74, \uc774\uc804\uc5d0 windows\uc5d0\uc11c \ud55c \uc120\ud0dd\uc774 journal \uc571\uc744 \ucc28\ub2e8\ud558\uace0 \uc788\uc744 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \uad00\ub9ac\uc790\uac00 Windows \ubcf4\uc548\uc758 \ubc29\ud654\ubcbd \ubc0f \ub124\ud2b8\uc6cc\ud06c \ubcf4\ud638 \u203a \ubc29\ud654\ubcbd\uc744 \ud1b5\ud574 \uc571 \ud5c8\uc6a9\uc5d0\uc11c \ud5c8\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk155 = \uc5f0\uacb0\ud55c \uc801 \uc5c6\uc74c\n\nk156 = \uc5f0\uacb0\ud55c \uc801 \uc5c6\uc74c \u00b7 \ud398\uc5b4\ub9c1: { $date }\n\nk157 = \ubc31\uc5c5 \uc5f4\uae30\n\nk158 = \ucd08\uae30 \uc124\uc815 \ud398\uc774\uc9c0 \uc5f4\uae30\n\nk159 = \uc0c8 \ud398\uc5b4\ub9c1 \ub9c1\ud06c \uc5f4\uae30\n\nk160 = \ub0b4 \uc800\ub110 \uc5f4\uae30\n\nk161 = try opening the page again\n\nk162 = \ud55c \ucef4\ud4e8\ud130\uc5d0\uc11c\ub294 \ud55c \ubc88\uc5d0 \uc800\ub110 \ud558\ub098\ub9cc \uc2e4\ud589\ub418\uba70, \uc774 \ucef4\ud4e8\ud130\uc758 \ub2e4\ub978 \uacc4\uc815\uc774 \uadf8 \uacc4\uc815\uc758 \uc800\ub110\uc744 \uc2e4\ud589 \uc911\uc785\ub2c8\ub2e4. \ud574\ub2f9 \uacc4\uc815\uc774 \uc800\ub110\uc744 \uc911\uc9c0\ud558\uac70\ub098 \ub85c\uadf8\uc544\uc6c3\ud558\uba74 \ub0b4 \uc800\ub110\uc744 \uc2dc\uc791\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk163 = \uc774 \ucef4\ud4e8\ud130\uc5d0\uc11c \ub2e4\ub978 \uacc4\uc815\uc758 \uc800\ub110\uc774 \uc2e4\ud589 \uc911\uc785\ub2c8\ub2e4\n\nk164 = your journal's page hasn't opened in your browser yet. if you see a blank tab, you can close it.\n\nk165 = \uc774 PC\uc758 solstone \uc571 \ud398\uc5b4\ub9c1\n\nk166 = \uc644\ub8cc\n\nk167 = \uc774\uc81c \"{ $label }\" \uae30\uae30\uac00 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4\n\nk168 = \uc774\uc81c \uc0c8 \uae30\uae30\uac00 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4\n\nk169 = \uadf8 \uae30\uae30\uc5d0 \uc774\uc640 \uac19\uc740 \ud45c\uc2dd\uc774 \ud45c\uc2dc\ub418\ub294\uc9c0 \ud655\uc778\ud55c \ub2e4\uc74c, \uadf8 \uae30\uae30\uc5d0\uc11c \ub2f5\ud558\uc138\uc694. \uc9c1\uc811 \ud398\uc5b4\ub9c1\ud558\uc9c0 \uc54a\uc558\uc2b5\ub2c8\uae4c?\n\nk170 = \uadf8 \uae30\uae30\uc5d0 \uc774\uc640 \uac19\uc740 \ud45c\uc2dd\uc774 \ud45c\uc2dc\ub418\ub294\uc9c0 \ud655\uc778\ud55c \ub2e4\uc74c, \uadf8 \uae30\uae30\uc5d0\uc11c \ub2f5\ud558\uc138\uc694. \uadf8 \uae30\uae30\ub294 \uc5b4\ub514\uc11c\ub098 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \uc9c1\uc811 \ud398\uc5b4\ub9c1\ud558\uc9c0 \uc54a\uc558\uc2b5\ub2c8\uae4c?\n\nk171 = solstone \uc571\uc774 \ubb3c\uc73c\uba74 \uc774\uc640 \uac19\uc740 \ud45c\uc2dd\uc774 \ud45c\uc2dc\ub418\ub294\uc9c0 \ud655\uc778\ud55c \ub2e4\uc74c, \uadf8 \uc571\uc5d0\uc11c \ub2f5\ud558\uc138\uc694. \uc9c1\uc811 \ud398\uc5b4\ub9c1\ud558\uc9c0 \uc54a\uc558\uc2b5\ub2c8\uae4c?\n\nk172 = \uc774 \uae30\uae30\uc758 \ud398\uc5b4\ub9c1\uc744 \ud574\uc81c\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uac70\ub098 \uae30\uae30 \ud654\uba74\uc5d0\uc11c \uc774 \uae30\uae30\ub97c \uc81c\uac70\ud558\uc138\uc694.\n\nk173 = \ud398\uc5b4\ub9c1\uc744 \ud574\uc81c\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \ud398\uc5b4\ub9c1\ud560 \ub54c\uae4c\uc9c0 \uadf8 \uae30\uae30\ub294 \ub0b4 \uc800\ub110\uc5d0 \uc5f0\uacb0\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4.\n\nk174 = \uc774 \uae30\uae30 \ud398\uc5b4\ub9c1 \ud574\uc81c\n\nk175 = \ub0b4 \uc800\ub110\uc774 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \ub2eb\ud600 \uc788\uc5b4\uc11c \uc544\uc9c1 \ub2e4\ub978 \uae30\uae30\uac00 \uc9c1\uc811 \uc5f0\uacb0\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4. \ub0b4 \uc800\ub110\uc744 \ub0b4 \ub124\ud2b8\uc6cc\ud06c\uc758 \uae30\uae30\uc5d0 \uc5f4\uac70\ub098, \ube44\uacf5\uac1c \ub124\ud2b8\uc6cc\ud06c\ub97c \ucf1c\uc11c \uc5b4\ub514\uc11c\ub098 \ud398\uc5b4\ub9c1\ud558\uc138\uc694. \uc774 PC\uc758 solstone \uc571\uc740 \uacc4\uc18d \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk176 = \ud398\uc5b4\ub9c1 \ucf54\ub4dc\n\nk177 = \ud398\uc5b4\ub9c1\uc744 \uc5f4\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk178 = \ucd94\uac00\ud560 \uae30\uae30\uc5d0\uc11c \uc774 \ucf54\ub4dc\ub97c \uc2a4\uce94\ud558\uac70\ub098 \ud398\uc5b4\ub9c1 \ub9c1\ud06c\ub97c \uc5ec\uc138\uc694.\n\nk179 = \ud398\uc5b4\ub9c1 \uc5ec\ub294 \uc911\u2026\n\nk180 = \uc774 \ud398\uc5b4\ub9c1 \ub9c1\ud06c\ub294 \uc774 PC\uc758 solstone \uc571\uc5d0\uc11c\ub9cc \uc0ac\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \ub9c1\ud06c\uac00 \ubcf5\uc0ac\ub418\uc5c8\uc73c\ub2c8 solstone \uc571\uc5d0 \ubd99\uc5ec\ub123\uc5b4 \ud398\uc5b4\ub9c1\ud558\uc138\uc694.\n\nk181 = \uc774 \ud398\uc5b4\ub9c1 \ub9c1\ud06c\ub294 \uc774 PC\uc758 solstone \uc571\uc5d0\uc11c\ub9cc \uc0ac\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4. \ub9c1\ud06c\ub97c \ubcf5\uc0ac\ud55c \ub2e4\uc74c solstone \uc571\uc5d0 \ubd99\uc5ec\ub123\uc5b4 \ud398\uc5b4\ub9c1\ud558\uc138\uc694.\n\nk182 = \ubc31\uc5c5\n\nk183 = \uae30\uae30\n\nk184 = \ud648\n\nk185 = \uc704\uce58\n\nk186 = \uc2e4\ud589 \uc0c1\ud0dc\n\nk187 = \uc790\ub3d9 \uc2dc\uc791\n\nk188 = \uc5c5\ub370\uc774\ud2b8\n\nk189 = \uc5f0\uacb0\ub41c \ub2e4\ub978 \uc800\ub110\n\nk190 = journal \uc885\ub8cc\n\nk191 = \ub0b4 \uc800\ub110\uc744 \uc911\uc9c0\ud558\ub294 \uc911\u2026\n\nk192 = \ub0b4 \uc800\ub110\uc5d0\uc11c \ube44\uacf5\uac1c \ub124\ud2b8\uc6cc\ud06c \ucf1c\uae30 \u2192\n\nk193 = \uc81c\uac70\n\nk194 = { $name } \ud56d\ubaa9\uc740 \ub354 \uc774\uc0c1 \ub0b4 \uc800\ub110\uc5d0 \uc811\uadfc\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4. \ub098\uc911\uc5d0 \ub2e4\uc2dc \ud398\uc5b4\ub9c1\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk195 = \uc774 \uae30\uae30\ub97c \uc81c\uac70\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk196 = { $name } \ud56d\ubaa9\uc744 \uc81c\uac70\ud558\uc2dc\uaca0\uc2b5\ub2c8\uae4c?\n\nk197 = \ub2e4\uc2dc \uc2dc\uc791\n\nk198 = \uc2e4\ud589 \uc0c1\ud0dc \u2192\n\nk199 = solstone \uc571\n\nk200 = \uc774 PC\uc5d0\uc11c \uc2e4\ud589\ub429\ub2c8\ub2e4. \ub9c8\uc774\ud06c, \ud654\uba74, \ucef4\ud4e8\ud130 \uc18c\ub9ac\ub294 \uc9c1\uc811 \ucf24 \ub54c\uae4c\uc9c0 \uac01\uac01 \uaebc\uc838 \uc788\uc2b5\ub2c8\ub2e4.\n\nk201 = \ub0b4 \uc800\ub110\n\nk202 = \uc5ec\uae30\uc5d0\uc11c \uc124\uc815\ud558\ub294 \ud56d\ubaa9\n\nk203 = \uc800\ub110 \ud3f4\ub354\n\nk204 = \uc774 \ud3f4\ub354\ub294 \uc774 PC\uc758 \ub2e4\ub978 \uc800\ub110\uacfc \uacb9\uce69\ub2c8\ub2e4. \ub2e4\ub978 \ud3f4\ub354\ub97c \uc120\ud0dd\ud558\uc138\uc694.\n\nk205 = \ub0b4 \uc800\ub110\uc774 \ubcf4\uad00\ud558\ub294 \ubaa8\ub4e0 \uac83\uc740 \uc774 PC\uc758 \uc774 \ud3f4\ub354\uc5d0 \ub0a8\uc2b5\ub2c8\ub2e4.\n\nk206 = \ub0b4 \uc800\ub110\uc774 \uc788\ub294 \uacf3\n\nk207 = { $path }\uc5d0 \uc788\ub294 \uc800\ub110\ub85c \ub3cc\uc544\uac00\uae30\n\nk208 = \ub0b4 \uc800\ub110\n\nk209 = \uc774 PC\uc5d0 \uc788\uc73c\uba70, \ub4e4\uc5b4\uc624\ub294 \ubaa8\ub4e0 \uac83\uc744 \ubcf4\uad00\ud569\ub2c8\ub2e4.\n\nk210 = \ubaa8\ub378 \uc694\uccad\uc740 \uc774 PC\uc5d0 \uba38\ubb45\ub2c8\ub2e4. \uacc4\uc18d\uc744 \uc120\ud0dd\ud558\uba74 \ub2e4\uc6b4\ub85c\ub4dc\uac00 \uc2dc\uc791\ub429\ub2c8\ub2e4.\n\nk211 = \uc774\ub984\uc744 \uc77c\ubc18 \ud14d\uc2a4\ud2b8\ub85c \uc785\ub825\ud558\uc138\uc694.\n\nk212 = \ud30c\uc77c \uacbd\ub85c\uac00 \uc544\ub2c8\ub77c \uc774\ub984\uc744 \uc785\ub825\ud558\uc138\uc694.\n\nk213 = \uc77c\ubc18\uc801\uc778 \ud638\uce6d\uc774 \uc544\ub2c8\ub77c \ud3c9\uc18c \uc4f0\ub294 \uc774\ub984\uc744 \uc785\ub825\ud558\uc138\uc694. \ub0b4 \uc800\ub110\uc740 \uc774 \uc774\ub984\uc73c\ub85c \ub098\ub97c \ub2e4\ub978 \uc0ac\ub78c\uacfc \uad6c\ubcc4\ud569\ub2c8\ub2e4.\n\nk214 = \uc800\ub110\uc5d0\uc11c \uc0ac\uc6a9\ud560 \uc774\ub984\uc744 \uc785\ub825\ud558\uc138\uc694.\n\nk215 = \ub0b4 \uc800\ub110\uc740 \uc694\uc57d\uacfc \uc804\uc0ac\ubb38\uc5d0\uc11c, \uadf8\ub9ac\uace0 \uc5b4\ub290 \ubaa9\uc18c\ub9ac\uac00 \ub0b4 \ubaa9\uc18c\ub9ac\uc778\uc9c0 \uad6c\ubcc4\ud560 \ub54c \uc774 \uc774\ub984\uc744 \uc0ac\uc6a9\ud569\ub2c8\ub2e4. \uc124\uc815\uc5d0\uc11c \uc5b8\uc81c\ub4e0 \ubc14\uafc0 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk216 = \uc774\ub984\n\nk217 = \uc774\ub984 \ub610\ub294 \ud3c9\uc18c \ubd88\ub9ac\ub294 \uc774\ub984\n\nk218 = \uc774 PC\uc5d0\uc11c\n\nk219 = \ubc31\uc5c5\uc5d0\uc11c \ubcf5\uc6d0\n\nk220 = \uc774 PC\uc5d0 \ub85c\uadf8\uc778\ud55c \ud6c4 \uc790\ub3d9\uc73c\ub85c \uc2dc\uc791\ud569\ub2c8\ub2e4.\n\nk221 = \ucd08\uae30 \uc124\uc815 \uc2dc\uc791\n\nk222 = 8\ub2e8\uacc4 \uc911 { $n }\ub2e8\uacc4\n\nk223 = \ucd08\uae30 \uc124\uc815\uc774 \ub05d\ub098\uae30 \uc804\uc5d0 \uc911\uc9c0\ub418\uc5c8\uc2b5\ub2c8\ub2e4.\n\nk224 = 1\ubd84 \uc815\ub3c4 \uac78\ub9b4 \uc218 \uc788\uc2b5\ub2c8\ub2e4.\n\nk225 = \ubb34\uc5c7\uc744 \uc120\ud0dd\ud558\ub4e0 \ub0b4 \uc800\ub110\uc740 \uc774 PC\uc5d0 \ub0a8\uc2b5\ub2c8\ub2e4. \uc5ec\uae30\uc11c\ub294 \uc0dd\uac01\uc744 \ucc98\ub9ac\ud560 \uacf3\ub9cc \uc815\ud569\ub2c8\ub2e4.\n\nk226 = \uc0dd\uac01\n\nk227 = \ub0b4 \uc800\ub110\uc774 \ubcf4\uad00\ud558\ub294 \uac83\uc744 \uc774\ud574\ud558\ub3c4\ub85d \ub3d5\uc2b5\ub2c8\ub2e4. \uc0dd\uac01\uc744 \ucc98\ub9ac\ud560 \uacf3\uc740 \ucd08\uae30 \uc124\uc815 \uc911\uc774\ub098 \ub098\uc911\uc5d0 \uc120\ud0dd\ud569\ub2c8\ub2e4.\n\nk228 = \uc0dd\uac01\uc740 \uc5b4\ub514\uc5d0\uc11c \ucc98\ub9ac\ub429\ub2c8\uae4c?\n\nk229 = \ub0b4 \uc800\ub110\uc744 \uc124\uc815\ud558\ub294 \uc911\n\nk230 = \ud30c\uc77c \ud0d0\uc0c9\uae30\uc5d0\uc11c \ubcf4\uae30\n\nk231 = \ub85c\uadf8\uc778 \uc2dc \uc2e4\ud589 \uc2e4\ud328\n\nk232 = { $i18nCategory ->\n   *[other] { NUMBER($quantity, useGrouping: 0) }\ubc14\uc774\ud2b8\n}\n\nk233 = { $value } GB\n\nk234 = { $value } KB\n\nk235 = { $value } MB\n\nk236 = { $value } TB\n\nk237 = \uc2dc\uc791\n\nk238 = \ub85c\uadf8\uc778\ud560 \ub54c \uc800\ub110 \uc2dc\uc791\n\nk239 = \uc790\ub3d9 \uc2dc\uc791\n\nk240 = \uc800\ub110 \uc0c1\ud0dc\ub97c \uc77d\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk241 = \ubaa8\ub378 \uc124\uc815 \uc911\n\nk242 = \uc774 PC \ud655\uc778 \uc911\n\nk243 = \ubaa8\ub378 \ub2e4\uc6b4\ub85c\ub4dc \uc911\n\nk244 = \ub0b4 \uc800\ub110 \uc900\ube44 \uc911\n\nk245 = \ub0b4 \uc800\ub110 \uc2dc\uc791 \uc911\n\nk246 = \uc911\uc9c0\n\nk247 = journal\n\nk248 = \ub2e4\uc2dc \uc2dc\ub3c4\n\nk249 = \uc54c \uc218 \uc5c6\uc74c\n\nk250 = \uc774\ub984 \uc5c6\ub294 \uae30\uae30\n\nk251 = \uadf8 \uc5c5\ub370\uc774\ud2b8 \uc791\uc5c5\uc744 \uc644\ub8cc\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk252 = \uc790\ub3d9\uc73c\ub85c \uc5c5\ub370\uc774\ud2b8 \ud655\uc778\n\nk253 = \ubc31\uadf8\ub77c\uc6b4\ub4dc\uc5d0\uc11c \uc5c5\ub370\uc774\ud2b8 \ub2e4\uc6b4\ub85c\ub4dc\n\nk254 = \uc790\ub3d9 \uc5c5\ub370\uc774\ud2b8\n\nk255 = \uc774 \uc5f0\uacb0\uc5d0\uc11c \ud5c8\uc6a9\ub418\uba74 \uc800\ub110 \uc571\uc774 \ubc31\uadf8\ub77c\uc6b4\ub4dc\uc5d0\uc11c \ub2e4\uc6b4\ub85c\ub4dc\ud569\ub2c8\ub2e4.\n\nk256 = { $target } \ubc84\uc804\uc744 \uc0ac\uc6a9\ud560 \uc218 \uc788\uc2b5\ub2c8\ub2e4\n\nk257 = \ub2e4\uc2dc \ud655\uc778\n\nk258 = \uc9c0\uae08 \ud655\uc778\n\nk259 = \ud655\uc778 \uc911\u2026\n\nk260 = { $downloaded } \ubc84\uc804\uc774 \ub2e4\uc6b4\ub85c\ub4dc\ub418\uc5b4 \uc788\uc2b5\ub2c8\ub2e4. \ub354 \uc0c8\ub85c\uc6b4 \ubc84\uc804\uc744 \ud655\uc778\ud558\ub294 \uc911\u2026\n\nk261 = \ub9e4\uc77c\n\nk262 = \uc774 \uc5f0\uacb0\uc740 \ub370\uc774\ud130 \ud1b5\uc2e0 \uc5f0\uacb0\uc774\uc5b4\uc11c \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub300\uae30 \uc911\uc785\ub2c8\ub2e4.\n\nk263 = \uc774 \uc5f0\uacb0\uc5d0\uc11c\ub294 \ubc31\uadf8\ub77c\uc6b4\ub4dc \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ud5c8\uc6a9\ub418\uc9c0 \uc54a\uc544 \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub300\uae30 \uc911\uc785\ub2c8\ub2e4.\n\nk264 = \uc774 \uc5f0\uacb0\uc740 \ub85c\ubc0d \uc911\uc774\uc5b4\uc11c \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub300\uae30 \uc911\uc785\ub2c8\ub2e4.\n\nk265 = \uc774 \uc5f0\uacb0\uc774 \ubc31\uadf8\ub77c\uc6b4\ub4dc \ub2e4\uc6b4\ub85c\ub4dc\ub97c \ud5c8\uc6a9\ud558\ub294\uc9c0 \uc54c \uc218 \uc5c6\uc5b4 \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub300\uae30 \uc911\uc785\ub2c8\ub2e4.\n\nk266 = \ub2e4\uc6b4\ub85c\ub4dc\n\nk267 = \uc0c8 \ubc84\uc804\uc758 \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub05d\ub0a0 \ub54c\uae4c\uc9c0 { $downloaded } \ubc84\uc804\uc740 \ub2e4\uc6b4\ub85c\ub4dc\ub41c \uc0c1\ud0dc\ub85c \uc720\uc9c0\ub429\ub2c8\ub2e4.\n\nk268 = { $target } \ub2e4\uc6b4\ub85c\ub4dc \uc911\n\nk269 = \uc800\ub110\uc774 \ud655\uc778\uc744 \ub9c8\uce58\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4.\n\nk270 = \uc800\ub110\uc774 \ud655\uc778\uc744 \ub9c8\uce58\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc6b4\ub85c\ub4dc\ud55c \uc5c5\ub370\uc774\ud2b8\ub294 \uc5ec\uc804\ud788 \uc5ec\uae30\uc5d0 \uc788\uc2b5\ub2c8\ub2e4.\n\nk271 = \ud655\uc778\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk272 = \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub05d\ub098\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4.\n\nk273 = \ub2e4\uc6b4\ub85c\ub4dc\uac00 \ub05d\ub098\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4. { $downloaded } \ubc84\uc804\uc740 \uc5ec\uc804\ud788 \ub2e4\uc6b4\ub85c\ub4dc\ub418\uc5b4 \uc788\uc2b5\ub2c8\ub2e4.\n\nk274 = \ub2e4\uc6b4\ub85c\ub4dc\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4\n\nk275 = \ub2e4\uc6b4\ub85c\ub4dc\ud55c \uc5c5\ub370\uc774\ud2b8\ub294 \uc5ec\uc804\ud788 \uc5ec\uae30\uc5d0 \uc788\uc2b5\ub2c8\ub2e4. \ub2e4\uc74c\uc5d0 \uc800\ub110 \uc571\uc774 \uc2dc\uc791\ub420 \ub54c \uc800\ub110\uc774 \uc5c5\ub370\uc774\ud2b8\ub97c \uc124\uce58\ud569\ub2c8\ub2e4.\n\nk276 = \ub2e4\uc6b4\ub85c\ub4dc\ud55c \uc5c5\ub370\uc774\ud2b8\ub97c \ub354 \uc774\uc0c1 \uc0ac\uc6a9\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4. \uc5c5\ub370\uc774\ud2b8\ub97c \ub2e4\uc2dc \ud655\uc778\ud558\uc138\uc694.\n\nk277 = \uc5c5\ub370\uc774\ud2b8\uac00 \ub05d\ub098\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4\n\nk278 = \uc5c5\ub370\uc774\ud2b8\ub97c \uc2dc\uc791\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \ub2e4\uc6b4\ub85c\ub4dc\ud55c \uc5c5\ub370\uc774\ud2b8\ub294 \uc5ec\uc804\ud788 \uc5ec\uae30\uc5d0 \uc788\uc2b5\ub2c8\ub2e4.\n\nk279 = \uc5c5\ub370\uc774\ud2b8\uac00 \uc2dc\uc791\ub418\uc9c0 \uc54a\uc558\uc2b5\ub2c8\ub2e4\n\nk280 = journal { $version }\n\nk281 = \ud655\uc778 \uc8fc\uae30\n\nk282 = \uc9c0\uae08 \uc124\uce58\n\nk283 = \uc800\ub110 \uc571\uc774 \uc5c5\ub370\uc774\ud2b8\ub97c \uc801\uc6a9\ud558\uace0 \uc788\uc2b5\ub2c8\ub2e4.\n\nk284 = { $downloaded } \uc124\uce58 \uc911\n\nk285 = \ubc29\uae08\n\nk286 = \ub9c8\uc9c0\ub9c9 \ud655\uc778: { $relative }\n\nk287 = \ub9e4\uc6d4\n\nk288 = \uc5c5\ub370\uc774\ud2b8\ub97c \ud655\uc778\ud55c \uc801 \uc5c6\uc74c\n\nk289 = \uc5c5\ub370\uc774\ud2b8 \uc124\uc815\uc744 \uc800\uc7a5\ud558\uc9c0 \ubabb\ud588\uc2b5\ub2c8\ub2e4. \uc571 \uc124\uc815 \ud30c\uc77c\uc744 \ud655\uc778\ud558\uace0 \ub2e4\uc2dc \uc2dc\ub3c4\ud558\uc138\uc694.\n\nk290 = \uc0ac\uc6a9 \ub370\uc774\ud130\ub294 \uc804\uc1a1\ub418\uc9c0 \uc54a\uc2b5\ub2c8\ub2e4. \ud655\uc778\ud560 \ub54c\ub294 \ubc84\uc804 \ubaa9\ub85d\uc744 \uac00\uc838\uc635\ub2c8\ub2e4. \ubc31\uadf8\ub77c\uc6b4\ub4dc \ub2e4\uc6b4\ub85c\ub4dc\ub294 \uc81c\ud55c\uc774 \uc5c6\ub294 \uc5f0\uacb0\uc5d0\uc11c\ub9cc \uc2e4\ud589\ub429\ub2c8\ub2e4.\n\nk291 = { $downloaded } \ubc84\uc804\uc774 \ub2e4\uc6b4\ub85c\ub4dc\ub418\uc5c8\uc2b5\ub2c8\ub2e4. \ub2e4\uc74c\uc5d0 \uc800\ub110 \uc571\uc774 \uc2dc\uc791\ub420 \ub54c \uc800\ub110\uc774 \uc774 \ubc84\uc804\uc744 \uc124\uce58\ud569\ub2c8\ub2e4.\n\nk292 = \ud655\uc778 \ub2e4\uc2dc \uc2dc\ub3c4\n\nk293 = \ub2e4\uc6b4\ub85c\ub4dc \ub2e4\uc2dc \uc2dc\ub3c4\n\nk294 = \uc774 \ube4c\ub4dc\ub294 \uc2a4\uc2a4\ub85c \uc5c5\ub370\uc774\ud2b8\ub97c \ud655\uc778\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4.\n\nk295 = \uc5c5\ub370\uc774\ud2b8\ub97c \uc0ac\uc6a9\ud560 \uc218 \uc5c6\uc2b5\ub2c8\ub2e4\n\nk296 = \uc800\ub110\uc774 \ucd5c\uc2e0 \uc0c1\ud0dc\uc785\ub2c8\ub2e4\n\nk297 = \ub9e4\uc8fc\n\nk298 = \ubb34\uc2a8 \uc77c\uc774 \uc788\uc5c8\ub294\uc9c0\n\nk299 = \ub0b4 \uae30\uae30\n\n",
};
// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc


function cardinal(val) { return { type: "cardinal", value: val }; }
function integer(val) { return { type: "integer", value: val }; }

const LOCALES = {
  "en-US": { bundleLocale: "en-US", cardinal: "en" },
  "es-419": { bundleLocale: "es-419", cardinal: "one-many" },
  "de": { bundleLocale: "de", cardinal: "en" },
  "it": { bundleLocale: "it", cardinal: "one-many" },
  "te": { bundleLocale: "te", cardinal: "en" },
  "th": { bundleLocale: "th", cardinal: "other" },
  "my": { bundleLocale: "my", cardinal: "other" },
  "hi": { bundleLocale: "hi", cardinal: "one-zero" },
  "zh-Hans": { bundleLocale: "zh", cardinal: "other" },
  "fr": { bundleLocale: "fr", cardinal: "one-zero-many" },
  "pt-BR": { bundleLocale: "pt-BR", cardinal: "one-zero-many" },
  "id": { bundleLocale: "id", cardinal: "other" },
  "ja": { bundleLocale: "ja", cardinal: "other" },
  "ko": { bundleLocale: "ko", cardinal: "other" },
};

const CATEGORIES = {
  "en": (n) => (n == 1) ? "one" : "other",
  "one-many": (n) => (n == 1) ? "one" : (n != 0 && n % 1000000 == 0) ? "many" : "other",
  "other": (n) => "other",
  "one-zero": (n) => (n == 0 || n == 1) ? "one" : "other",
  "one-zero-many": (n) => (n == 0 || n == 1) ? "one" : (n != 0 && n % 1000000 == 0) ? "many" : "other",
};

const MESSAGES = {
  "journal.windows.add.device": {
    resourceKey: "k0",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.admin.terminal": {
    resourceKey: "k1",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.adopt.landing.line": {
    resourceKey: "k2",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.backup.line": {
    resourceKey: "k3",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.backup.title": {
    resourceKey: "k4",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.brand": {
    resourceKey: "k5",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.browser.failed": {
    resourceKey: "k6",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.browser.line": {
    resourceKey: "k7",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.browser.title": {
    resourceKey: "k8",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.cancel": {
    resourceKey: "k9",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.choose.location": {
    resourceKey: "k10",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.close": {
    resourceKey: "k11",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.confirmed.line": {
    resourceKey: "k12",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.continue.button": {
    resourceKey: "k13",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.continue.in.solstone": {
    resourceKey: "k14",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.copied": {
    resourceKey: "k15",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.copied.about": {
    resourceKey: "k16",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.copy.about": {
    resourceKey: "k17",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.copy.about.failed": {
    resourceKey: "k18",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.copy.link": {
    resourceKey: "k19",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.countdown": {
    resourceKey: "k20",
    formatIntent: "text",
    arguments: [
      { name: "time", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.devices.empty.body": {
    resourceKey: "k21",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.empty.title": {
    resourceKey: "k22",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.load.failed": {
    resourceKey: "k23",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.loading": {
    resourceKey: "k24",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.not.running.body": {
    resourceKey: "k25",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.not.running.title": {
    resourceKey: "k26",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.peer": {
    resourceKey: "k27",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.devices.title": {
    resourceKey: "k28",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.disk.used": {
    resourceKey: "k29",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.display.not.running": {
    resourceKey: "k30",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.display.other.account": {
    resourceKey: "k31",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.display.running": {
    resourceKey: "k32",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.display.starting": {
    resourceKey: "k33",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.display.stopped": {
    resourceKey: "k34",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.display.stopping": {
    resourceKey: "k35",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.download.solstone": {
    resourceKey: "k36",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.downloads.progress": {
    resourceKey: "k37",
    formatIntent: "text",
    arguments: [
      { name: "done", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "total", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.boot.parameter": {
    resourceKey: "k38",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.cli.no.reason": {
    resourceKey: "k39",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.cli.run": {
    resourceKey: "k40",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.cli.run.failed": {
    resourceKey: "k41",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.download.changed": {
    resourceKey: "k42",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.flow.intent": {
    resourceKey: "k43",
    formatIntent: "text",
    arguments: [
      { name: "intent", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.folder.missing": {
    resourceKey: "k44",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.folder.picker.failed": {
    resourceKey: "k45",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.folder.required": {
    resourceKey: "k46",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.handoff.claimed": {
    resourceKey: "k47",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.handoff.dismiss": {
    resourceKey: "k48",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.handoff.failed": {
    resourceKey: "k49",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.bytes": {
    resourceKey: "k50",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.count": {
    resourceKey: "k51",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.empty": {
    resourceKey: "k52",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.no.image": {
    resourceKey: "k53",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.no.size": {
    resourceKey: "k54",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.png": {
    resourceKey: "k55",
    formatIntent: "text",
    arguments: [
      { name: "side", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.icon.size": {
    resourceKey: "k56",
    formatIntent: "text",
    arguments: [
      { name: "side", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.journal.address": {
    resourceKey: "k57",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.journal.offline": {
    resourceKey: "k58",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.journal.response": {
    resourceKey: "k59",
    formatIntent: "text",
    arguments: [
      { name: "status", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.journal.unexpected": {
    resourceKey: "k60",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.mark.changed": {
    resourceKey: "k61",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.operation.busy": {
    resourceKey: "k62",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.page.unsupported": {
    resourceKey: "k63",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.pairing.link": {
    resourceKey: "k64",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.parameter.missing": {
    resourceKey: "k65",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.prefs.unreadable": {
    resourceKey: "k66",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.redirect": {
    resourceKey: "k67",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.request.unknown": {
    resourceKey: "k68",
    formatIntent: "text",
    arguments: [
      { name: "command", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.route.unknown": {
    resourceKey: "k69",
    formatIntent: "text",
    arguments: [
      { name: "method", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.runtime.missing": {
    resourceKey: "k70",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.actions": {
    resourceKey: "k71",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.continuation": {
    resourceKey: "k72",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.continuation.unreadable": {
    resourceKey: "k73",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.copy": {
    resourceKey: "k74",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.setup.sequence": {
    resourceKey: "k75",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.start": {
    resourceKey: "k76",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.setup.start.failed": {
    resourceKey: "k77",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.state": {
    resourceKey: "k78",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.unfinished": {
    resourceKey: "k79",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.wait": {
    resourceKey: "k80",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.shell.open": {
    resourceKey: "k81",
    formatIntent: "text",
    arguments: [
      { name: "target", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.shell.open.failed": {
    resourceKey: "k82",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.signin.open": {
    resourceKey: "k83",
    formatIntent: "text",
    arguments: [
      { name: "opened", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.signin.open.failed": {
    resourceKey: "k84",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.signin.write": {
    resourceKey: "k85",
    formatIntent: "text",
    arguments: [
      { name: "result", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.signin.write.failed": {
    resourceKey: "k86",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.status.missing": {
    resourceKey: "k87",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.status.schema": {
    resourceKey: "k88",
    formatIntent: "text",
    arguments: [
      { name: "schema", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.step.save": {
    resourceKey: "k89",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.terminal.open": {
    resourceKey: "k90",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.terminal.open.failed": {
    resourceKey: "k91",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.thinking.choice": {
    resourceKey: "k92",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.thinking.unavailable": {
    resourceKey: "k93",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.window.open": {
    resourceKey: "k94",
    formatIntent: "text",
    arguments: [
      { name: "reason", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.window.open.generic": {
    resourceKey: "k95",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.health": {
    resourceKey: "k96",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.healthy": {
    resourceKey: "k97",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.home.line": {
    resourceKey: "k98",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.home.title": {
    resourceKey: "k99",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.journal.found": {
    resourceKey: "k100",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.last.seen": {
    resourceKey: "k101",
    formatIntent: "text",
    arguments: [
      { name: "relative", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.last.seen.just.now": {
    resourceKey: "k102",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.last.seen.just.now.paired": {
    resourceKey: "k103",
    formatIntent: "text",
    arguments: [
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.last.seen.paired": {
    resourceKey: "k104",
    formatIntent: "text",
    arguments: [
      { name: "relative", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.last.seen.unknown": {
    resourceKey: "k105",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.last.seen.unknown.paired": {
    resourceKey: "k106",
    formatIntent: "text",
    arguments: [
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.link.expired.body": {
    resourceKey: "k107",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.link.expired.title": {
    resourceKey: "k108",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location": {
    resourceKey: "k109",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.handoff.choice": {
    resourceKey: "k110",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.handoff.dismiss": {
    resourceKey: "k111",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.leave.setup.confirm": {
    resourceKey: "k112",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.new.journal.hosted.share": {
    resourceKey: "k113",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.other.journals": {
    resourceKey: "k114",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.same.mark": {
    resourceKey: "k115",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.shared.hosted": {
    resourceKey: "k116",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.start.new.journal": {
    resourceKey: "k117",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.start.new.journal.confirm": {
    resourceKey: "k118",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.start.new.journal.confirm.title": {
    resourceKey: "k119",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.start.new.journal.help": {
    resourceKey: "k120",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.switch.button": {
    resourceKey: "k121",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.switch.confirm": {
    resourceKey: "k122",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.switch.confirm.title": {
    resourceKey: "k123",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.switch.to.journal": {
    resourceKey: "k124",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.title": {
    resourceKey: "k125",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.action": {
    resourceKey: "k126",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.body": {
    resourceKey: "k127",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.clear": {
    resourceKey: "k128",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.failed": {
    resourceKey: "k129",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.off": {
    resourceKey: "k130",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.title": {
    resourceKey: "k131",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.empty.name": {
    resourceKey: "k132",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.name": {
    resourceKey: "k133",
    formatIntent: "text",
    arguments: [
      { name: "first", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "second", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "words", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.mark.placeholder.words": {
    resourceKey: "k134",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.unavailable.name": {
    resourceKey: "k135",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.unavailable.words": {
    resourceKey: "k136",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.models.downloading": {
    resourceKey: "k137",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.models.missing": {
    resourceKey: "k138",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.close.confirm": {
    resourceKey: "k139",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.close.cta": {
    resourceKey: "k140",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.closed": {
    resourceKey: "k141",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.closed.help": {
    resourceKey: "k142",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.closed.help.windows": {
    resourceKey: "k143",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.failed": {
    resourceKey: "k144",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.load.failed": {
    resourceKey: "k145",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.not.reachable": {
    resourceKey: "k146",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open": {
    resourceKey: "k147",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.agents": {
    resourceKey: "k148",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.agents.windows": {
    resourceKey: "k149",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.cta": {
    resourceKey: "k150",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.direct": {
    resourceKey: "k151",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.direct.windows": {
    resourceKey: "k152",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.until": {
    resourceKey: "k153",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.until.windows": {
    resourceKey: "k154",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.never.connected": {
    resourceKey: "k155",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.never.connected.paired": {
    resourceKey: "k156",
    formatIntent: "text",
    arguments: [
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.open.backup": {
    resourceKey: "k157",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.browser": {
    resourceKey: "k158",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.fresh.link": {
    resourceKey: "k159",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.journal": {
    resourceKey: "k160",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.page.again": {
    resourceKey: "k161",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.other.account.body": {
    resourceKey: "k162",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.other.account.title": {
    resourceKey: "k163",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.page.unopened": {
    resourceKey: "k164",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pair.this.pc": {
    resourceKey: "k165",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.done": {
    resourceKey: "k166",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.heading": {
    resourceKey: "k167",
    formatIntent: "text",
    arguments: [
      { name: "label", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.paired.heading.unnamed": {
    resourceKey: "k168",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.note": {
    resourceKey: "k169",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.note.anywhere": {
    resourceKey: "k170",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.note.this.pc": {
    resourceKey: "k171",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.remove.failed": {
    resourceKey: "k172",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.removed": {
    resourceKey: "k173",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.unpair": {
    resourceKey: "k174",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.closed": {
    resourceKey: "k175",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.code": {
    resourceKey: "k176",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.failed.title": {
    resourceKey: "k177",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.instructions": {
    resourceKey: "k178",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.opening": {
    resourceKey: "k179",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.this.pc": {
    resourceKey: "k180",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.this.pc.copy": {
    resourceKey: "k181",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.backup": {
    resourceKey: "k182",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.devices": {
    resourceKey: "k183",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.home": {
    resourceKey: "k184",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.journal": {
    resourceKey: "k185",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.run": {
    resourceKey: "k186",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.startup": {
    resourceKey: "k187",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.updates": {
    resourceKey: "k188",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.peer.journals": {
    resourceKey: "k189",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.quit": {
    resourceKey: "k190",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.quitting": {
    resourceKey: "k191",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.relay.setup": {
    resourceKey: "k192",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.remove": {
    resourceKey: "k193",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.remove.body": {
    resourceKey: "k194",
    formatIntent: "text",
    arguments: [
      { name: "name", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.remove.failed": {
    resourceKey: "k195",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.remove.title": {
    resourceKey: "k196",
    formatIntent: "text",
    arguments: [
      { name: "name", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.restart": {
    resourceKey: "k197",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.run.state.link": {
    resourceKey: "k198",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.app.term": {
    resourceKey: "k199",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.app.text": {
    resourceKey: "k200",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.band": {
    resourceKey: "k201",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.fits.title": {
    resourceKey: "k202",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.label": {
    resourceKey: "k203",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.overlaps": {
    resourceKey: "k204",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.text": {
    resourceKey: "k205",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.title": {
    resourceKey: "k206",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.go.back.to.journal": {
    resourceKey: "k207",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.setup.journal.term": {
    resourceKey: "k208",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.journal.text": {
    resourceKey: "k209",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.local.desc": {
    resourceKey: "k210",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.error.invalid": {
    resourceKey: "k211",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.error.path": {
    resourceKey: "k212",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.error.placeholder": {
    resourceKey: "k213",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.error.required": {
    resourceKey: "k214",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.help": {
    resourceKey: "k215",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.label": {
    resourceKey: "k216",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.placeholder": {
    resourceKey: "k217",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.on.this.pc": {
    resourceKey: "k218",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.restore.from.backup": {
    resourceKey: "k219",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.sign.in": {
    resourceKey: "k220",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.start": {
    resourceKey: "k221",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.step": {
    resourceKey: "k222",
    formatIntent: "text",
    arguments: [
      { name: "n", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.setup.stopped": {
    resourceKey: "k223",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.subtitle": {
    resourceKey: "k224",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.lead": {
    resourceKey: "k225",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.term": {
    resourceKey: "k226",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.text": {
    resourceKey: "k227",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.title": {
    resourceKey: "k228",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.title": {
    resourceKey: "k229",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.show.in.explorer": {
    resourceKey: "k230",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.signin.failed": {
    resourceKey: "k231",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.size.bytes": {
    resourceKey: "k232",
    formatIntent: "cardinal",
    selectorVar: "quantity",
    arguments: [
      { name: "quantity", type: "cardinal", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.gb": {
    resourceKey: "k233",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.kb": {
    resourceKey: "k234",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.mb": {
    resourceKey: "k235",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.tb": {
    resourceKey: "k236",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.start": {
    resourceKey: "k237",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.start.at.sign.in": {
    resourceKey: "k238",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.startup.title": {
    resourceKey: "k239",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.status.failed": {
    resourceKey: "k240",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.brain": {
    resourceKey: "k241",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.doctor": {
    resourceKey: "k242",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.install.models": {
    resourceKey: "k243",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.journal": {
    resourceKey: "k244",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.service": {
    resourceKey: "k245",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.stop": {
    resourceKey: "k246",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.title": {
    resourceKey: "k247",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.try.again": {
    resourceKey: "k248",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.unknown": {
    resourceKey: "k249",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.unnamed.device": {
    resourceKey: "k250",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.action.failed": {
    resourceKey: "k251",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.auto.check": {
    resourceKey: "k252",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.auto.download": {
    resourceKey: "k253",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.automatic": {
    resourceKey: "k254",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.available.subtitle": {
    resourceKey: "k255",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.available.title": {
    resourceKey: "k256",
    formatIntent: "text",
    arguments: [
      { name: "target", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.check.again": {
    resourceKey: "k257",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.check.now": {
    resourceKey: "k258",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.checking": {
    resourceKey: "k259",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.checking.with.downloaded": {
    resourceKey: "k260",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.day": {
    resourceKey: "k261",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.metered": {
    resourceKey: "k262",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.restricted": {
    resourceKey: "k263",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.roaming": {
    resourceKey: "k264",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.unknown": {
    resourceKey: "k265",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.download": {
    resourceKey: "k266",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.downloading.retains.downloaded": {
    resourceKey: "k267",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.downloading.title": {
    resourceKey: "k268",
    formatIntent: "text",
    arguments: [
      { name: "target", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.failure.check.body": {
    resourceKey: "k269",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.check.retained.body": {
    resourceKey: "k270",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.check.title": {
    resourceKey: "k271",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.download.body": {
    resourceKey: "k272",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.download.retained.body": {
    resourceKey: "k273",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.failure.download.title": {
    resourceKey: "k274",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.install.body": {
    resourceKey: "k275",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.install.missing": {
    resourceKey: "k276",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.install.title": {
    resourceKey: "k277",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.stop.body": {
    resourceKey: "k278",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.stop.title": {
    resourceKey: "k279",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.header": {
    resourceKey: "k280",
    formatIntent: "text",
    arguments: [
      { name: "version", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.how.often": {
    resourceKey: "k281",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.install": {
    resourceKey: "k282",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.installing.subtitle": {
    resourceKey: "k283",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.installing.title": {
    resourceKey: "k284",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.just.now": {
    resourceKey: "k285",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.last.checked": {
    resourceKey: "k286",
    formatIntent: "text",
    arguments: [
      { name: "relative", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.month": {
    resourceKey: "k287",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.never.checked": {
    resourceKey: "k288",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.prefs.save.failed": {
    resourceKey: "k289",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.privacy": {
    resourceKey: "k290",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.ready.title": {
    resourceKey: "k291",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.retry.check": {
    resourceKey: "k292",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.retry.download": {
    resourceKey: "k293",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.unavailable.subtitle": {
    resourceKey: "k294",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.unavailable.title": {
    resourceKey: "k295",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.up.to.date": {
    resourceKey: "k296",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.week": {
    resourceKey: "k297",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.what.happened": {
    resourceKey: "k298",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.your.devices": {
    resourceKey: "k299",
    formatIntent: "text",
    arguments: [
    ],
  },
};

const BUNDLES = new Map();

function getBundle(locale, useIsolating) {
  const cacheKey = `${locale}:${useIsolating}`;
  let bundle = BUNDLES.get(cacheKey);
  if (!bundle) {
    const locInfo = LOCALES[locale];
    if (!locInfo) throw new Error(`Unknown locale: ${locale}`);
    const ftlSource = CATALOGS[locale];
    if (ftlSource === undefined) throw new Error(`Unknown catalog: ${locale}`);
    const resource = new FluentResource(ftlSource);
    bundle = new FluentBundle(locInfo.bundleLocale, { useIsolating });
    const errors = bundle.addResource(resource);
    if (errors.length > 0) throw new Error(`FTL errors: ${errors.join(", ")}`);
    BUNDLES.set(cacheKey, bundle);
  }
  return bundle;
}

function render(locale, messageId, args = [], { useIsolating = true } = {}) {
  if (typeof useIsolating !== "boolean") throw new Error("Expected boolean useIsolating");
  const locInfo = LOCALES[locale];
  if (!locInfo) throw new Error(`Unknown locale: ${locale}`);

  const msgInfo = MESSAGES[messageId];
  if (!msgInfo) throw new Error(`Unknown message: ${messageId}`);

  const seen = new Set();
  for (const [k] of args) {
    if (seen.has(k)) throw new Error(`Duplicate argument: ${k}`);
    seen.add(k);
  }

  const declaredMap = new Map(msgInfo.arguments.map(a => [a.name, a]));
  for (const [k] of args) {
    if (!declaredMap.has(k)) throw new Error(`Unknown argument: ${k}`);
  }
  for (const k of declaredMap.keys()) {
    if (!seen.has(k)) throw new Error(`Missing argument: ${k}`);
  }

  const fArgs = {};
  let selectedVariant = msgInfo.enumDefault || null;

  for (const [k, v] of args) {
    const spec = declaredMap.get(k);
    if (spec.type === "string") {
      if (typeof v !== "string") throw new Error(`Expected string for ${k}`);
      if (msgInfo.formatIntent === "enum" && msgInfo.selectorVar === k) {
        if (msgInfo.enumValues.includes(v)) {
          selectedVariant = v;
        } else {
          selectedVariant = msgInfo.enumDefault;
        }
      }
      fArgs[k] = v;
    } else if (spec.type === "boolean") {
      if (typeof v !== "boolean") throw new Error(`Expected boolean for ${k}`);
      fArgs[k] = v ? "true" : "false";
    } else if (spec.type === "integer") {
      if (v && typeof v === "object" && v.type === "cardinal") throw new Error(`Expected integer, got cardinal for ${k}`);
      const num = (v && typeof v === "object" && v.type === "integer") ? v.value : v;
      if (typeof num !== "number" && typeof num !== "bigint") throw new Error(`Expected number for ${k}`);
      if (typeof num === "number" && (!Number.isFinite(num) || !Number.isInteger(num))) throw new Error(`Expected integer number for ${k}`);
      const nVal = BigInt(num);
      const minVal = spec.min !== null ? BigInt(spec.min) : -9007199254740991n;
      const maxVal = spec.max !== null ? BigInt(spec.max) : 9007199254740991n;
      const effMin = minVal < -9007199254740991n ? -9007199254740991n : minVal;
      const effMax = maxVal > 9007199254740991n ? 9007199254740991n : maxVal;
      if (nVal < effMin || nVal > effMax) throw new Error(`Out of range for ${k}`);
      fArgs[k] = Number(nVal);
    } else if (spec.type === "cardinal") {
      if (v && typeof v === "object" && v.type === "integer") throw new Error(`Expected cardinal, got integer for ${k}`);
      const num = (v && typeof v === "object" && v.type === "cardinal") ? v.value : v;
      if (typeof num !== "number" && typeof num !== "bigint") throw new Error(`Expected number for ${k}`);
      if (typeof num === "number" && (!Number.isFinite(num) || !Number.isInteger(num))) throw new Error(`Expected integer number for ${k}`);
      const nVal = BigInt(num);
      const minVal = spec.min !== null ? BigInt(spec.min) : -2147483648n;
      const maxVal = spec.max !== null ? BigInt(spec.max) : 2147483647n;
      const effMin = minVal < -2147483648n ? -2147483648n : minVal;
      const effMax = maxVal > 2147483647n ? 2147483647n : maxVal;
      if (nVal < effMin || nVal > effMax) throw new Error(`Out of range for ${k}`);
      fArgs[k] = Number(nVal);
    }
  }

  if (msgInfo.formatIntent === "cardinal") {
    const select = CATEGORIES[locInfo.cardinal];
    fArgs.i18nCategory = select ? select(Math.abs(fArgs[msgInfo.selectorVar])) : "other";
  }

  const bundle = getBundle(locale, useIsolating);

  const targetKey = msgInfo.formatIntent === "enum" ? (msgInfo.variantKeys[selectedVariant] || msgInfo.defaultKey) : msgInfo.resourceKey;
  const message = bundle.getMessage(targetKey);
  if (!message || !message.value) throw new Error(`Message not found: ${targetKey}`);

  const formatErrors = [];
  const output = bundle.formatPattern(message.value, fArgs, formatErrors);
  if (formatErrors.length > 0) throw new Error(`Format error: ${formatErrors.join(", ")}`);
  return output;
}
globalThis.SolstoneI18nBundles ??= Object.create(null);
globalThis.SolstoneI18nBundles["journal-windows-app"] = Object.freeze({render, integer, cardinal, messageIds: Object.freeze(Object.keys(MESSAGES))});
})();
