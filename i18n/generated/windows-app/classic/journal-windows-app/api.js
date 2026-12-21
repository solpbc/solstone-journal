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
"en-US": "k0 = pair a device\n\nk1 = open a terminal\n\nk2 = nothing moved. your journal was always here.\n\nk3 = backup keeps your journal safe. set it up from your journal.\n\nk4 = backup\n\nk5 = solstone\n\nk6 = your browser didn't open.\n\nk7 = this window moves on when you finish.\n\nk8 = finish setting up in your browser\n\nk9 = cancel\n\nk10 = choose\n\nk11 = close\n\nk12 = this is your journal\n\nk13 = continue\n\nk14 = continue in the solstone app\n\nk15 = copied \u2713\n\nk16 = copied\n\nk17 = copy\n\nk18 = couldn't copy. select the text and copy it.\n\nk19 = copy pairing link\n\nk20 = expires in { $time }\n\nk21 = pair a device and it joins your journal.\n\nk22 = no devices yet\n\nk23 = couldn't load your devices\n\nk24 = loading devices\u2026\n\nk25 = start the journal, then try again.\n\nk26 = your journal isn't running\n\nk27 = another journal\n\nk28 = devices\n\nk29 = disk used\n\nk30 = not running\n\nk31 = not running\n\nk32 = running\n\nk33 = starting\u2026\n\nk34 = stopped\n\nk35 = stopping\u2026\n\nk36 = download the solstone app for windows\n\nk37 = { $done } of { $total }\n\nk38 = task_installed must be a boolean\n\nk39 = journal didn't say why\n\nk40 = couldn't run { \"solstone journal\" }: { $error }\n\nk41 = that download isn't the one on screen\n\nk42 = unknown flow intent { $intent }\n\nk43 = that folder isn't there\n\nk44 = choose where your journal lives\n\nk45 = setup has already started in the solstone app. open it to finish.\n\nk46 = couldn't skip app setup. quit and reopen the journal app to check setup.\n\nk47 = could not continue in the solstone app. try again.\n\nk48 = an icon image isn't bytes\n\nk49 = too many icon images\n\nk50 = no icon images\n\nk51 = no icon image\n\nk52 = no icon size\n\nk53 = the { $side } px icon image is not a { $side } px PNG\n\nk54 = unexpected icon size { $side }\n\nk55 = that isn't your journal's address\n\nk56 = the journal isn't answering\n\nk57 = your journal answered { $status }\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = that mark isn't the one on screen\n\nk60 = another action is already running. wait for it to finish, then try again.\n\nk61 = that page isn't one the app opens\n\nk62 = that isn't a pairing link\n\nk63 = missing on parameter\n\nk64 = couldn't save your journal list. check your app settings file and try again.\n\nk65 = unexpected redirect destination\n\nk66 = unknown request { $command }\n\nk67 = { $method } { $path } isn't a journal route the app uses\n\nk68 = this PC is missing the Microsoft Edge WebView2 Runtime. install the WebView2 Runtime from Microsoft, then open journal again.\n\nk69 = native setup actions are unavailable in this build\n\nk70 = finish setting up in the solstone app before changing journals.\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = invalid setup copy JSON: { $error }\n\nk73 = setup sequence is unavailable in this build\n\nk74 = couldn't start setup: { $error }\n\nk75 = the journal's setup state could not be read\n\nk76 = setup didn't finish\n\nk77 = setup didn't finish: { $error }\n\nk78 = windows couldn't open { $target }\n\nk79 = couldn't open that folder.\n\nk80 = couldn't open the sign-in list (windows error { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = couldn't change the sign-in list (windows error { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = the journal reported no status\n\nk85 = unexpected status schema { $schema }\n\nk86 = could not save this step. try again.\n\nk87 = couldn't open a terminal: { $error }\n\nk88 = unknown thinking choice\n\nk89 = local thinking is unavailable on this device\n\nk90 = the journal app couldn't open its window.{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = status\n\nk93 = running\n\nk94 = this app keeps your journal running on this PC. your journal itself opens in your browser.\n\nk95 = your journal, at a glance\n\nk96 = journal found\n\nk97 = last seen { $relative }\n\nk98 = last seen just now\n\nk99 = last seen just now \u00b7 paired { $date }\n\nk100 = last seen { $relative } \u00b7 paired { $date }\n\nk101 = last seen unknown\n\nk102 = last seen unknown \u00b7 paired { $date }\n\nk103 = open a fresh pairing link to pair a device.\n\nk104 = pairing link expired\n\nk105 = location\n\nk106 = to change journals, finish setup in the solstone app or skip that step. you can pair the app later in devices.\n\nk107 = skip app setup\n\nk108 = setup stops.\n\nk109 = if you restore this journal's backup there, the new journal takes it over, and this one stops backing up until you turn it on again.\n\nk110 = other journals on this PC\n\nk111 = both have the same mark, so your devices reach whichever one is running.\n\nk112 = the one in { $path } shares this encrypted backup operated by sol pbc, and only one can use it. if this journal stops backing up, turn it on again in backup.\n\nk113 = start a new journal\n\nk114 = your journal in { $path } stops and stays there, unchanged. setup starts next, where you can restore from a backup.\n\nk115 = start a new journal?\n\nk116 = your journal stops and stays in its folder, unchanged. during setup you can restore from a backup, and you can come back to this one here.\n\nk117 = switch\n\nk118 = your journal in { $path } stops and stays there, unchanged. you can come back to it here.\n\nk119 = switch to the journal in { $path }?\n\nk120 = switch to this journal\n\nk121 = let's create your journal on this PC\n\nk122 = clear dashboard PIN\n\nk123 = your memories stay in your journal. the dashboard will open without a PIN on every device.\n\nk124 = clear PIN\n\nk125 = couldn't clear the dashboard PIN. try again.\n\nk126 = dashboard PIN is off.\n\nk127 = clear dashboard PIN?\n\nk128 = your journal, not set up yet\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = your\u00b7journal\n\nk131 = your journal's mark, unavailable right now\n\nk132 = mark\u00b7unavailable\n\nk133 = downloading\u2026\n\nk134 = repair or reinstall the journal app, then restart your journal.\n\nk135 = close your journal to devices on your network? any device connected over your network now will disconnect.\n\nk136 = close to devices on your network\n\nk137 = closed to devices on your network\n\nk138 = the solstone app on this PC can still pair from here, and so can another device once your private network is on. to pair a phone or another computer over your own network, open your journal to it.\n\nk139 = the solstone app on this PC can still pair from here, and so can another device once your private network is on. to pair a phone or another computer over your own network, open your journal to it. windows may then ask whether journal can use the network, and on a standard account an administrator has to allow it.\n\nk140 = couldn't change whether your journal is open to devices on your network. try again.\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = devices can't reach your journal right now.\n\nk143 = open to devices on your network\n\nk144 = your journal stays open to devices on your network while \"agents on your network\" is on.\n\nk145 = your journal stays open to devices on your network while \"agents on your network\" is on. if windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking journal. an administrator can allow it in Windows Security, under Firewall & network protection \u203a Allow an app through firewall.\n\nk146 = open to devices on your network\n\nk147 = devices on the same network can pair with your journal directly.\n\nk148 = devices on the same network can pair with your journal directly. if windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking journal. an administrator can allow it in Windows Security, under Firewall & network protection \u203a Allow an app through firewall.\n\nk149 = your journal stays open to devices on your network while \"agents on your network\" is on. it closes to them when you turn that off in agents, in your journal.\n\nk150 = your journal stays open to devices on your network while \"agents on your network\" is on. it closes to them when you turn that off in agents, in your journal. if windows didn't ask and a device still can't reach your journal, an earlier choice in windows may be blocking journal. an administrator can allow it in Windows Security, under Firewall & network protection \u203a Allow an app through firewall.\n\nk151 = never connected\n\nk152 = never connected \u00b7 paired { $date }\n\nk153 = open backup\n\nk154 = open the setup page\n\nk155 = open a fresh pairing link\n\nk156 = open your journal\n\nk157 = one journal runs on a computer at a time, and another account here is running its own. yours can start once that account stops its journal or logs off.\n\nk158 = another account's journal is running on this computer\n\nk159 = pair the solstone app on this PC\n\nk160 = done\n\nk161 = \"{ $label }\" can now reach your journal\n\nk162 = a new device can now reach your journal\n\nk163 = on that device, check it shows this same mark, then answer there. didn't pair it?\n\nk164 = on that device, check it shows this same mark, then answer there. it can reach your journal from anywhere. didn't pair it?\n\nk165 = if the solstone app asks, check it shows this same mark, then answer there. didn't pair it?\n\nk166 = couldn't unpair this device. try again, or remove it under devices.\n\nk167 = unpaired. the device can't reach your journal until it's paired again.\n\nk168 = unpair this device\n\nk169 = your journal is closed to devices on your network, so another device can't reach it directly yet. open your journal to devices on your network, or turn on your private network to pair from anywhere. the solstone app on this PC can still pair.\n\nk170 = pairing code\n\nk171 = couldn't open pairing\n\nk172 = scan this code or open the pairing link on the device you want to add.\n\nk173 = opening pairing\u2026\n\nk174 = this pairing link works only for the solstone app on this PC. it's copied, so paste it into the solstone app to pair.\n\nk175 = this pairing link works only for the solstone app on this PC. copy it, then paste it into the solstone app to pair.\n\nk176 = backup\n\nk177 = devices\n\nk178 = home\n\nk179 = location\n\nk180 = run state\n\nk181 = startup\n\nk182 = updates\n\nk183 = peer journals\n\nk184 = quit journal\n\nk185 = stopping your journal\u2026\n\nk186 = turn on your private network in your journal \u2192\n\nk187 = remove\n\nk188 = { $name } loses access to your journal. you can pair it again later.\n\nk189 = couldn't remove this device\n\nk190 = remove { $name }?\n\nk191 = restart\n\nk192 = run state \u2192\n\nk193 = the solstone app\n\nk194 = runs on this PC. your microphone, screen and computer sound each stay off until you turn them on.\n\nk195 = your journal\n\nk196 = what this sets up\n\nk197 = journal folder\n\nk198 = this folder overlaps another journal on this PC. choose a different folder.\n\nk199 = everything your journal keeps stays in this folder, on this PC.\n\nk200 = where your journal lives\n\nk201 = go back to the journal in { $path }\n\nk202 = your journal\n\nk203 = lives on this PC and keeps everything that goes into it.\n\nk204 = model requests stay on this PC. continue starts the download.\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = on this PC\n\nk209 = restore from a backup\n\nk210 = start automatically after you sign in to this PC.\n\nk211 = start setup\n\nk212 = step { $n } of 8\n\nk213 = setup stopped before it finished.\n\nk214 = this can take a minute.\n\nk215 = your journal stays on this PC whatever you choose. this only decides where thinking happens.\n\nk216 = thinking\n\nk217 = helps your journal make sense of what it keeps. you choose where during setup, or later.\n\nk218 = where does the thinking happen?\n\nk219 = setting up your journal\n\nk220 = show in File Explorer\n\nk221 = sign-in launch failed\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = start\n\nk228 = start the journal when you sign in\n\nk229 = startup\n\nk230 = couldn't read journal status\n\nk231 = setting up the model\n\nk232 = checking this PC\n\nk233 = downloading models\n\nk234 = preparing your journal\n\nk235 = starting your journal\n\nk236 = stop\n\nk237 = journal\n\nk238 = try again\n\nk239 = unknown\n\nk240 = unnamed device\n\nk241 = couldn't complete that update action. try again.\n\nk242 = check for updates automatically\n\nk243 = download updates in the background\n\nk244 = automatic updates\n\nk245 = the journal app will download it in the background when this connection allows it.\n\nk246 = version { $target } is available\n\nk247 = check again\n\nk248 = check now\n\nk249 = checking\u2026\n\nk250 = version { $downloaded } is downloaded. checking for a newer one\u2026\n\nk251 = every day\n\nk252 = this connection is metered, so the download is waiting.\n\nk253 = this connection does not allow a background download, so it is waiting.\n\nk254 = this connection is roaming, so the download is waiting.\n\nk255 = the connection is not known to allow a background download, so it is waiting.\n\nk256 = download\n\nk257 = version { $downloaded } stays downloaded until the new one finishes.\n\nk258 = downloading { $target }\n\nk259 = the journal could not finish the check.\n\nk260 = the journal could not finish the check. the downloaded update is still here.\n\nk261 = the check failed\n\nk262 = the download did not finish.\n\nk263 = the download did not finish. version { $downloaded } is still downloaded.\n\nk264 = the download failed\n\nk265 = the downloaded update is still here. the journal installs it the next time the journal app starts.\n\nk266 = the downloaded update is no longer available. check for an update again.\n\nk267 = the update did not finish\n\nk268 = the update could not start. the downloaded update is still here.\n\nk269 = the update did not start\n\nk270 = journal { $version }\n\nk271 = how often\n\nk272 = install now\n\nk273 = the journal app is applying the update.\n\nk274 = installing { $downloaded }\n\nk275 = just now\n\nk276 = last checked { $relative }\n\nk277 = every month\n\nk278 = never checked for updates\n\nk279 = no usage data is sent. a check fetches the version list. a background download runs only on an unrestricted connection.\n\nk280 = version { $downloaded } is downloaded. the journal installs it the next time the journal app starts.\n\nk281 = retry check\n\nk282 = retry download\n\nk283 = this build cannot check for updates on its own.\n\nk284 = updates are unavailable\n\nk285 = the journal is up to date\n\nk286 = every week\n\nk287 = what happened\n\nk288 = your devices\n\n",
"es-419": "k0 = vincular un dispositivo\n\nk1 = abrir una terminal\n\nk2 = nada se movi\u00f3. tu diario siempre estuvo aqu\u00ed.\n\nk3 = la copia de seguridad mantiene tu diario a salvo. config\u00farala desde tu diario.\n\nk4 = copia de seguridad\n\nk5 = solstone\n\nk6 = tu navegador no se abri\u00f3.\n\nk7 = al terminar, esta ventana pasa al siguiente paso.\n\nk8 = termina de configurar en tu navegador\n\nk9 = cancelar\n\nk10 = elegir\n\nk11 = cerrar\n\nk12 = este es tu diario\n\nk13 = continuar\n\nk14 = continuar en la app de solstone\n\nk15 = copiado \u2713\n\nk16 = copiado\n\nk17 = copiar\n\nk18 = no se pudo copiar. selecciona el texto y c\u00f3pialo.\n\nk19 = copiar enlace de vinculaci\u00f3n\n\nk20 = vence en { $time }\n\nk21 = vincula un dispositivo y se une a tu diario.\n\nk22 = todav\u00eda no hay dispositivos\n\nk23 = no se pudieron cargar tus dispositivos\n\nk24 = cargando dispositivos\u2026\n\nk25 = inicia el diario y vuelve a intentarlo.\n\nk26 = tu diario no est\u00e1 en ejecuci\u00f3n\n\nk27 = otro diario\n\nk28 = dispositivos\n\nk29 = espacio en disco utilizado\n\nk30 = no est\u00e1 en ejecuci\u00f3n\n\nk31 = no est\u00e1 en ejecuci\u00f3n\n\nk32 = en ejecuci\u00f3n\n\nk33 = iniciando\u2026\n\nk34 = detenido\n\nk35 = deteniendo\u2026\n\nk36 = descargar la app de solstone para windows\n\nk37 = { $done } de { $total }\n\nk38 = task_installed debe ser un booleano\n\nk39 = el diario no dijo por qu\u00e9\n\nk40 = no se pudo ejecutar { \"solstone journal\" }: { $error }\n\nk41 = esa descarga no es la que est\u00e1 en pantalla\n\nk42 = intenci\u00f3n de flujo desconocida { $intent }\n\nk43 = esa carpeta no est\u00e1\n\nk44 = elige d\u00f3nde vive tu diario\n\nk45 = la configuraci\u00f3n inicial ya comenz\u00f3 en la app de solstone. \u00e1brela para terminar.\n\nk46 = no se pudo omitir la configuraci\u00f3n inicial de la app. sal de la app del diario y vu\u00e9lvela a abrir para revisar la configuraci\u00f3n inicial.\n\nk47 = no se pudo continuar en la app de solstone. vuelve a intentarlo.\n\nk48 = la imagen del icono no est\u00e1 en bytes\n\nk49 = demasiadas im\u00e1genes de icono\n\nk50 = no hay im\u00e1genes de icono\n\nk51 = no hay imagen de icono\n\nk52 = no hay tama\u00f1o de icono\n\nk53 = la imagen de icono de { $side } px no es un PNG de { $side } px\n\nk54 = tama\u00f1o de icono inesperado { $side }\n\nk55 = esa no es la direcci\u00f3n de tu diario\n\nk56 = el diario no responde\n\nk57 = tu diario respondi\u00f3 { $status }\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = esa marca no es la que est\u00e1 en pantalla\n\nk60 = ya hay otra acci\u00f3n en curso. espera a que termine y vuelve a intentarlo.\n\nk61 = la app no abre esa p\u00e1gina\n\nk62 = ese no es un enlace de vinculaci\u00f3n\n\nk63 = falta el par\u00e1metro on\n\nk64 = no se pudo guardar la lista de tus diarios. revisa el archivo de configuraci\u00f3n de la app y vuelve a intentarlo.\n\nk65 = destino de redirecci\u00f3n inesperado\n\nk66 = solicitud desconocida { $command }\n\nk67 = { $method } { $path } no es una ruta del diario que la app use\n\nk68 = a esta PC le falta Microsoft Edge WebView2 Runtime. instala WebView2 Runtime desde Microsoft y luego abre journal de nuevo.\n\nk69 = las acciones nativas de configuraci\u00f3n inicial no est\u00e1n disponibles en esta compilaci\u00f3n\n\nk70 = termina la configuraci\u00f3n inicial en la app de solstone antes de cambiar de diario.\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = JSON de textos de configuraci\u00f3n no v\u00e1lido: { $error }\n\nk73 = la secuencia de configuraci\u00f3n inicial no est\u00e1 disponible en esta compilaci\u00f3n\n\nk74 = no se pudo iniciar la configuraci\u00f3n inicial: { $error }\n\nk75 = no se pudo leer el estado de configuraci\u00f3n inicial del diario\n\nk76 = la configuraci\u00f3n inicial no termin\u00f3\n\nk77 = la configuraci\u00f3n inicial no termin\u00f3: { $error }\n\nk78 = windows no pudo abrir { $target }\n\nk79 = couldn't open that folder.\n\nk80 = no se pudo abrir la lista de apps de inicio (error de windows { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = no se pudo cambiar la lista de apps de inicio (error de windows { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = el diario no report\u00f3 ning\u00fan estado\n\nk85 = esquema de estado inesperado { $schema }\n\nk86 = no se pudo guardar este paso. vuelve a intentarlo.\n\nk87 = no se pudo abrir una terminal: { $error }\n\nk88 = elecci\u00f3n de razonamiento desconocida\n\nk89 = el razonamiento local no est\u00e1 disponible en este dispositivo\n\nk90 = la app del diario no pudo abrir su ventana.{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = estado\n\nk93 = en ejecuci\u00f3n\n\nk94 = esta app mantiene tu diario en ejecuci\u00f3n en esta PC. tu diario en s\u00ed se abre en tu navegador.\n\nk95 = tu diario, de un vistazo\n\nk96 = diario encontrado\n\nk97 = \u00faltima conexi\u00f3n: { $relative }\n\nk98 = \u00faltima conexi\u00f3n: justo ahora\n\nk99 = \u00faltima conexi\u00f3n: justo ahora \u00b7 vinculaci\u00f3n: { $date }\n\nk100 = \u00faltima conexi\u00f3n: { $relative } \u00b7 vinculaci\u00f3n: { $date }\n\nk101 = \u00faltima conexi\u00f3n desconocida\n\nk102 = \u00faltima conexi\u00f3n desconocida \u00b7 vinculaci\u00f3n: { $date }\n\nk103 = abre un enlace de vinculaci\u00f3n nuevo para vincular un dispositivo.\n\nk104 = enlace de vinculaci\u00f3n vencido\n\nk105 = ubicaci\u00f3n\n\nk106 = para cambiar de diario, termina la configuraci\u00f3n inicial en la app de solstone u omite ese paso. puedes vincular la app m\u00e1s tarde en dispositivos.\n\nk107 = omitir configuraci\u00f3n inicial de la app\n\nk108 = la configuraci\u00f3n inicial se detiene.\n\nk109 = si restauras ah\u00ed la copia de seguridad de este diario, el diario nuevo se hace cargo de ella, y este deja de hacer la copia de seguridad hasta que la vuelvas a activar.\n\nk110 = otros diarios en esta PC\n\nk111 = ambos tienen la misma marca, as\u00ed que tus dispositivos se conectan con el que est\u00e9 en ejecuci\u00f3n.\n\nk112 = el que est\u00e1 en { $path } comparte esta copia de seguridad cifrada operada por sol pbc, y solo uno puede usarla. si este diario deja de hacer la copia de seguridad, vuelve a activarla en copia de seguridad.\n\nk113 = iniciar un diario nuevo\n\nk114 = tu diario en { $path } se detiene y se queda ah\u00ed, sin cambios. despu\u00e9s empieza la configuraci\u00f3n inicial, donde puedes restaurar desde una copia de seguridad.\n\nk115 = \u00bfiniciar un diario nuevo?\n\nk116 = tu diario se detiene y se queda en su carpeta, sin cambios. durante la configuraci\u00f3n inicial puedes restaurar desde una copia de seguridad, y puedes volver a este desde aqu\u00ed.\n\nk117 = cambiar\n\nk118 = tu diario en { $path } se detiene y se queda ah\u00ed, sin cambios. puedes volver a \u00e9l desde aqu\u00ed.\n\nk119 = \u00bfcambiar al diario en { $path }?\n\nk120 = cambiar a este diario\n\nk121 = vamos a crear tu diario en esta PC\n\nk122 = borrar PIN del panel\n\nk123 = tus recuerdos se quedan en tu diario. el panel se abrir\u00e1 sin PIN en todos los dispositivos.\n\nk124 = borrar PIN\n\nk125 = no se pudo borrar el PIN del panel. vuelve a intentarlo.\n\nk126 = el PIN del panel est\u00e1 desactivado.\n\nk127 = \u00bfborrar el PIN del panel?\n\nk128 = tu diario, todav\u00eda sin configurar\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = tu\u00b7diario\n\nk131 = la marca de tu diario, no disponible ahora\n\nk132 = marca\u00b7no disponible\n\nk133 = descargando\u2026\n\nk134 = repara o reinstala la app del diario y luego reinicia tu diario.\n\nk135 = \u00bfcerrar tu diario a los dispositivos en tu red? cualquier dispositivo conectado por tu red ahora se desconectar\u00e1.\n\nk136 = cerrar a los dispositivos en tu red\n\nk137 = cerrado a los dispositivos en tu red\n\nk138 = la app de solstone en esta PC todav\u00eda puede vincularse desde aqu\u00ed, y otro dispositivo tambi\u00e9n cuando tu red privada est\u00e9 activada. para vincular un tel\u00e9fono u otra computadora por tu propia red, abre tu diario a esa red.\n\nk139 = la app de solstone en esta PC todav\u00eda puede vincularse desde aqu\u00ed, y otro dispositivo tambi\u00e9n cuando tu red privada est\u00e9 activada. para vincular un tel\u00e9fono u otra computadora por tu propia red, abre tu diario a esa red. windows puede entonces preguntar si journal puede usar la red, y en una cuenta est\u00e1ndar un administrador tiene que permitirlo.\n\nk140 = no se pudo cambiar si tu diario est\u00e1 abierto a los dispositivos en tu red. vuelve a intentarlo.\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = los dispositivos no pueden conectarse con tu diario en este momento.\n\nk143 = abierto a los dispositivos de tu red\n\nk144 = tu diario se queda abierto a los dispositivos en tu red mientras \"agentes en tu red\" est\u00e1 activado.\n\nk145 = tu diario se queda abierto a los dispositivos en tu red mientras \"agentes en tu red\" est\u00e1 activado. si windows no pregunt\u00f3 y un dispositivo todav\u00eda no puede conectarse con tu diario, una opci\u00f3n que elegiste antes en windows puede estar bloqueando journal. un administrador puede permitir el acceso en Seguridad de Windows \u203a Firewall y protecci\u00f3n de red \u203a Permitir a una aplicaci\u00f3n atravesar el firewall.\n\nk146 = abrir a los dispositivos de tu red\n\nk147 = los dispositivos en la misma red pueden vincularse directamente con tu diario.\n\nk148 = los dispositivos en la misma red pueden vincularse directamente con tu diario. si windows no pregunt\u00f3 y un dispositivo todav\u00eda no puede conectarse con tu diario, una opci\u00f3n que elegiste antes en windows puede estar bloqueando journal. un administrador puede permitir el acceso en Seguridad de Windows \u203a Firewall y protecci\u00f3n de red \u203a Permitir a una aplicaci\u00f3n atravesar el firewall.\n\nk149 = tu diario sigue abierto a los dispositivos de tu red mientras \"agentes en tu red\" est\u00e9 activado. se cierra para esos dispositivos cuando desactivas la opci\u00f3n en agentes, en tu diario.\n\nk150 = tu diario sigue abierto a los dispositivos de tu red mientras \"agentes en tu red\" est\u00e9 activado. se cierra para esos dispositivos cuando desactivas la opci\u00f3n en agentes, en tu diario. si windows no pregunt\u00f3 y un dispositivo todav\u00eda no puede conectarse con tu diario, una opci\u00f3n que elegiste antes en windows puede estar bloqueando journal. un administrador puede permitir el acceso en Seguridad de Windows \u203a Firewall y protecci\u00f3n de red \u203a Permitir a una aplicaci\u00f3n atravesar el firewall.\n\nk151 = nunca se conect\u00f3\n\nk152 = nunca se conect\u00f3 \u00b7 vinculado el { $date }\n\nk153 = abrir copia de seguridad\n\nk154 = abrir la p\u00e1gina de configuraci\u00f3n inicial\n\nk155 = abrir un enlace de vinculaci\u00f3n nuevo\n\nk156 = abrir tu diario\n\nk157 = solo puede funcionar un diario a la vez en una computadora. aqu\u00ed, otra cuenta ya est\u00e1 ejecutando el suyo. el tuyo podr\u00e1 iniciarse cuando la persona que usa esa cuenta detenga su diario o cierre sesi\u00f3n.\n\nk158 = el diario de otra cuenta se est\u00e1 ejecutando en esta computadora\n\nk159 = vincular la app de solstone en esta PC\n\nk160 = listo\n\nk161 = \"{ $label }\" ya puede conectarse con tu diario\n\nk162 = un dispositivo nuevo ya puede conectarse con tu diario\n\nk163 = en ese dispositivo, revisa que muestre esta misma marca y responde ah\u00ed. \u00bfno lo vinculaste?\n\nk164 = en ese dispositivo, revisa que muestre esta misma marca y responde ah\u00ed. puede conectarse con tu diario desde cualquier lugar. \u00bfno lo vinculaste?\n\nk165 = si la app de solstone pregunta, revisa que muestre esta misma marca y responde ah\u00ed. \u00bfno lo vinculaste?\n\nk166 = no se pudo desvincular este dispositivo. vuelve a intentarlo, o qu\u00edtalo en dispositivos.\n\nk167 = desvinculado. el dispositivo no puede conectarse con tu diario hasta que se vuelva a vincular.\n\nk168 = desvincular este dispositivo\n\nk169 = tu diario est\u00e1 cerrado a los dispositivos en tu red, as\u00ed que otro dispositivo todav\u00eda no puede conectar con \u00e9l directamente. abre tu diario a los dispositivos en tu red, o activa tu red privada para vincular desde cualquier lugar. la app de solstone en esta PC todav\u00eda puede vincularse.\n\nk170 = c\u00f3digo de vinculaci\u00f3n\n\nk171 = no se pudo abrir la vinculaci\u00f3n\n\nk172 = escanea este c\u00f3digo o abre el enlace de vinculaci\u00f3n en el dispositivo que quieres agregar.\n\nk173 = abriendo la vinculaci\u00f3n\u2026\n\nk174 = este enlace de vinculaci\u00f3n solo funciona para la app de solstone en esta PC. est\u00e1 copiado, as\u00ed que p\u00e9galo en la app de solstone para vincular.\n\nk175 = este enlace de vinculaci\u00f3n solo funciona para la app de solstone en esta PC. c\u00f3pialo y luego p\u00e9galo en la app de solstone para vincular.\n\nk176 = copia de seguridad\n\nk177 = dispositivos\n\nk178 = inicio\n\nk179 = ubicaci\u00f3n\n\nk180 = estado de ejecuci\u00f3n\n\nk181 = arranque\n\nk182 = actualizaciones\n\nk183 = diarios pares\n\nk184 = salir de journal\n\nk185 = deteniendo tu diario\u2026\n\nk186 = activa tu red privada en tu diario \u2192\n\nk187 = quitar\n\nk188 = { $name } pierde el acceso a tu diario. puedes volver a vincularlo m\u00e1s tarde.\n\nk189 = no se pudo quitar este dispositivo\n\nk190 = \u00bfquitar { $name }?\n\nk191 = reiniciar\n\nk192 = estado de ejecuci\u00f3n \u2192\n\nk193 = la app de solstone\n\nk194 = se ejecuta en esta PC. tu micr\u00f3fono, tu pantalla y el sonido de la computadora permanecen desactivados hasta que los actives.\n\nk195 = tu diario\n\nk196 = qu\u00e9 configura esto\n\nk197 = carpeta del diario\n\nk198 = esta carpeta se superpone con otro diario en esta PC. elige una carpeta distinta.\n\nk199 = todo lo que tu diario guarda se queda en esta carpeta, en esta PC.\n\nk200 = d\u00f3nde vive tu diario\n\nk201 = volver al diario en { $path }\n\nk202 = tu diario\n\nk203 = vive en esta PC y guarda todo lo que entra en \u00e9l.\n\nk204 = las solicitudes al modelo se quedan en esta PC. \"continuar\" inicia la descarga.\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = en esta PC\n\nk209 = restaurar desde una copia de seguridad\n\nk210 = iniciar autom\u00e1ticamente despu\u00e9s de que inicies sesi\u00f3n en esta PC.\n\nk211 = iniciar la configuraci\u00f3n inicial\n\nk212 = paso { $n } de 8\n\nk213 = la configuraci\u00f3n inicial se detuvo antes de terminar.\n\nk214 = esto puede tardar un minuto.\n\nk215 = elijas lo que elijas, tu diario se queda en esta PC. esta elecci\u00f3n solo determina d\u00f3nde ocurre el razonamiento.\n\nk216 = razonamiento\n\nk217 = ayuda a tu diario a darle sentido a lo que guarda. eliges d\u00f3nde durante la configuraci\u00f3n inicial, o m\u00e1s tarde.\n\nk218 = \u00bfd\u00f3nde ocurre el razonamiento?\n\nk219 = configurando tu diario\n\nk220 = mostrar en Explorador de archivos\n\nk221 = fall\u00f3 el arranque al iniciar sesi\u00f3n\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = iniciar\n\nk228 = iniciar el diario cuando inicies sesi\u00f3n\n\nk229 = arranque\n\nk230 = no se pudo leer el estado del diario\n\nk231 = configurando el modelo\n\nk232 = revisando esta PC\n\nk233 = descargando modelos\n\nk234 = preparando tu diario\n\nk235 = iniciando tu diario\n\nk236 = detener\n\nk237 = journal\n\nk238 = reintentar\n\nk239 = desconocido\n\nk240 = dispositivo sin nombre\n\nk241 = couldn't complete that update action. try again.\n\nk242 = buscar actualizaciones autom\u00e1ticamente\n\nk243 = descargar actualizaciones en segundo plano\n\nk244 = actualizaciones autom\u00e1ticas\n\nk245 = la app del diario la va a descargar en segundo plano cuando esta conexi\u00f3n la permita.\n\nk246 = la versi\u00f3n { $target } est\u00e1 disponible\n\nk247 = revisar de nuevo\n\nk248 = revisar ahora\n\nk249 = revisando\u2026\n\nk250 = la versi\u00f3n { $downloaded } est\u00e1 descargada. revisando si hay una m\u00e1s nueva\u2026\n\nk251 = cada d\u00eda\n\nk252 = esta conexi\u00f3n es de uso medido, as\u00ed que la descarga est\u00e1 en espera.\n\nk253 = esta conexi\u00f3n no permite una descarga en segundo plano, as\u00ed que la descarga est\u00e1 en espera.\n\nk254 = esta conexi\u00f3n est\u00e1 en itinerancia, as\u00ed que la descarga est\u00e1 en espera.\n\nk255 = no se sabe si la conexi\u00f3n permite descargas en segundo plano. por eso la descarga est\u00e1 en espera.\n\nk256 = descargar\n\nk257 = la versi\u00f3n { $downloaded } se queda descargada hasta que la nueva termine.\n\nk258 = descargando { $target }\n\nk259 = el diario no pudo terminar la revisi\u00f3n.\n\nk260 = el diario no pudo terminar la b\u00fasqueda. la actualizaci\u00f3n descargada sigue aqu\u00ed.\n\nk261 = fall\u00f3 la revisi\u00f3n\n\nk262 = la descarga no termin\u00f3.\n\nk263 = la descarga no termin\u00f3. la versi\u00f3n { $downloaded } sigue descargada.\n\nk264 = fall\u00f3 la descarga\n\nk265 = la actualizaci\u00f3n descargada sigue aqu\u00ed. el diario la instala la pr\u00f3xima vez que inicia la app del diario.\n\nk266 = la actualizaci\u00f3n descargada ya no est\u00e1 disponible. vuelve a buscar una actualizaci\u00f3n.\n\nk267 = la actualizaci\u00f3n no termin\u00f3\n\nk268 = la actualizaci\u00f3n no pudo iniciar. la actualizaci\u00f3n descargada sigue aqu\u00ed.\n\nk269 = la actualizaci\u00f3n no inici\u00f3\n\nk270 = journal { $version }\n\nk271 = con qu\u00e9 frecuencia\n\nk272 = instalar ahora\n\nk273 = la app del diario est\u00e1 aplicando la actualizaci\u00f3n.\n\nk274 = instalando { $downloaded }\n\nk275 = justo ahora\n\nk276 = \u00faltima revisi\u00f3n { $relative }\n\nk277 = cada mes\n\nk278 = nunca se buscaron actualizaciones\n\nk279 = no se env\u00edan datos de uso. una revisi\u00f3n obtiene la lista de versiones. una descarga en segundo plano solo ocurre en una conexi\u00f3n sin restricciones.\n\nk280 = la versi\u00f3n { $downloaded } est\u00e1 descargada. el diario la instala la pr\u00f3xima vez que inicia la app del diario.\n\nk281 = reintentar la b\u00fasqueda\n\nk282 = reintentar la descarga\n\nk283 = esta compilaci\u00f3n no puede buscar actualizaciones por su cuenta.\n\nk284 = las actualizaciones no est\u00e1n disponibles\n\nk285 = el diario est\u00e1 actualizado\n\nk286 = cada semana\n\nk287 = qu\u00e9 pas\u00f3\n\nk288 = tus dispositivos\n\n",
"de": "k0 = Ger\u00e4t koppeln\n\nk1 = Terminal \u00f6ffnen\n\nk2 = nichts wurde verschoben. dein Journal war immer hier.\n\nk3 = eine Sicherung sch\u00fctzt dein Journal. richte sie direkt in deinem Journal ein.\n\nk4 = Sicherung\n\nk5 = solstone\n\nk6 = dein Browser hat sich nicht ge\u00f6ffnet.\n\nk7 = sobald du fertig bist, zeigt dieses Fenster den n\u00e4chsten Schritt.\n\nk8 = Ersteinrichtung in deinem Browser abschlie\u00dfen\n\nk9 = abbrechen\n\nk10 = w\u00e4hlen\n\nk11 = schlie\u00dfen\n\nk12 = das ist dein Journal\n\nk13 = fortfahren\n\nk14 = in der solstone-App fortfahren\n\nk15 = kopiert \u2713\n\nk16 = kopiert\n\nk17 = kopieren\n\nk18 = das Kopieren ist nicht gelungen. w\u00e4hle den Text aus und kopiere ihn.\n\nk19 = Kopplungslink kopieren\n\nk20 = l\u00e4uft in { $time } ab\n\nk21 = kopple ein Ger\u00e4t, und es tritt deinem Journal bei.\n\nk22 = noch keine Ger\u00e4te\n\nk23 = deine Ger\u00e4te lie\u00dfen sich nicht laden\n\nk24 = Ger\u00e4te werden geladen\u2026\n\nk25 = starte das Journal, dann versuch es noch einmal.\n\nk26 = dein Journal l\u00e4uft nicht\n\nk27 = ein anderes Journal\n\nk28 = Ger\u00e4te\n\nk29 = belegter Speicherplatz\n\nk30 = l\u00e4uft nicht\n\nk31 = l\u00e4uft nicht\n\nk32 = l\u00e4uft\n\nk33 = wird gestartet\u2026\n\nk34 = gestoppt\n\nk35 = wird gestoppt\u2026\n\nk36 = solstone-App f\u00fcr Windows herunterladen\n\nk37 = { $done } von { $total }\n\nk38 = task_installed muss ein boolescher Wert sein\n\nk39 = das Journal hat nicht gesagt, warum\n\nk40 = { \"solstone journal\" } lie\u00df sich nicht ausf\u00fchren: { $error }\n\nk41 = dieser Download ist nicht der auf dem Bildschirm\n\nk42 = unbekannter Ablauf-Intent { $intent }\n\nk43 = dieser Ordner ist nicht da\n\nk44 = w\u00e4hle, wo dein Journal liegt\n\nk45 = die Ersteinrichtung hat in der solstone-App bereits begonnen. \u00f6ffne die App, um die Ersteinrichtung abzuschlie\u00dfen.\n\nk46 = die App-Ersteinrichtung konnte nicht \u00fcbersprungen werden. beende die Journal-App und \u00f6ffne sie erneut, um die Ersteinrichtung zu pr\u00fcfen.\n\nk47 = in der solstone-App lie\u00df sich nicht fortfahren. versuch es noch einmal.\n\nk48 = ein Symbolbild liegt nicht als Bytes vor\n\nk49 = zu viele Symbolbilder\n\nk50 = keine Symbolbilder\n\nk51 = kein Symbolbild\n\nk52 = keine Symbolgr\u00f6\u00dfe\n\nk53 = das Symbolbild mit { $side } px ist kein PNG mit { $side } px\n\nk54 = unerwartete Symbolgr\u00f6\u00dfe { $side }\n\nk55 = das ist nicht die Adresse deines Journals\n\nk56 = das Journal antwortet nicht\n\nk57 = dein Journal hat mit { $status } geantwortet\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = diese mark ist nicht die auf dem Bildschirm\n\nk60 = eine andere Aktion l\u00e4uft bereits. warte, bis sie fertig ist, und versuch es dann noch einmal.\n\nk61 = die App \u00f6ffnet diese Seite nicht\n\nk62 = das ist kein Kopplungslink\n\nk63 = Parameter on fehlt\n\nk64 = die Liste deiner Journale konnte nicht gespeichert werden. pr\u00fcfe die Einstellungsdatei der App und versuch es noch einmal.\n\nk65 = unerwartetes Weiterleitungsziel\n\nk66 = unbekannte Anfrage { $command }\n\nk67 = { $method } { $path } ist keine Journal-Route, die die App nutzt\n\nk68 = auf diesem PC fehlt die Microsoft Edge WebView2 Runtime. installiere die WebView2 Runtime von Microsoft und \u00f6ffne journal danach erneut.\n\nk69 = systemeigene Ersteinrichtungsaktionen sind in diesem Build nicht verf\u00fcgbar\n\nk70 = schlie\u00dfe die Ersteinrichtung in der solstone-App ab, bevor du das Journal wechselst.\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = ung\u00fcltiges JSON des Ersteinrichtungstexts: { $error }\n\nk73 = die Sequenz der Ersteinrichtung ist in diesem Build nicht verf\u00fcgbar\n\nk74 = Ersteinrichtung konnte nicht gestartet werden: { $error }\n\nk75 = der Ersteinrichtungszustand des Journals lie\u00df sich nicht lesen\n\nk76 = Ersteinrichtung nicht abgeschlossen\n\nk77 = Ersteinrichtung nicht abgeschlossen: { $error }\n\nk78 = Windows konnte { $target } nicht \u00f6ffnen\n\nk79 = couldn't open that folder.\n\nk80 = die Liste der Autostart-Apps lie\u00df sich nicht \u00f6ffnen (Windows-Fehler { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = die Liste der Autostart-Apps lie\u00df sich nicht \u00e4ndern (Windows-Fehler { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = das Journal hat keinen Status gemeldet\n\nk85 = unerwartetes Statusschema { $schema }\n\nk86 = dieser Schritt lie\u00df sich nicht speichern. versuch es noch einmal.\n\nk87 = ein Terminal lie\u00df sich nicht \u00f6ffnen: { $error }\n\nk88 = unbekannte Wahl f\u00fcrs Denken\n\nk89 = lokales Denken ist auf diesem Ger\u00e4t nicht verf\u00fcgbar\n\nk90 = die Journal-App konnte ihr Fenster nicht \u00f6ffnen.{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = Status\n\nk93 = l\u00e4uft\n\nk94 = diese App h\u00e4lt dein Journal auf diesem PC am Laufen. dein Journal selbst \u00f6ffnet sich in deinem Browser.\n\nk95 = dein Journal, auf einen Blick\n\nk96 = Journal gefunden\n\nk97 = zuletzt verbunden: { $relative }\n\nk98 = zuletzt verbunden: gerade eben\n\nk99 = zuletzt verbunden: gerade eben \u00b7 gekoppelt: { $date }\n\nk100 = zuletzt verbunden: { $relative } \u00b7 gekoppelt: { $date }\n\nk101 = letzte Verbindung unbekannt\n\nk102 = letzte Verbindung unbekannt \u00b7 gekoppelt: { $date }\n\nk103 = \u00f6ffne einen neuen Kopplungslink, um ein Ger\u00e4t zu koppeln.\n\nk104 = Kopplungslink abgelaufen\n\nk105 = Ort\n\nk106 = um das Journal zu wechseln, schlie\u00dfe die Ersteinrichtung in der solstone-App ab oder \u00fcberspringe diesen Schritt. du kannst die App sp\u00e4ter unter Ger\u00e4te koppeln.\n\nk107 = App-Ersteinrichtung \u00fcberspringen\n\nk108 = die Ersteinrichtung stoppt.\n\nk109 = wenn du die Sicherung dieses Journals dort wiederherstellst, \u00fcbernimmt das neue Journal sie, und dieses sichert nicht mehr, bis du sie wieder einschaltest.\n\nk110 = andere Journale auf diesem PC\n\nk111 = beide haben dieselbe mark. deine Ger\u00e4te erreichen also das Journal, das gerade l\u00e4uft.\n\nk112 = das Journal in { $path } teilt sich diese von sol pbc betriebene verschl\u00fcsselte Sicherung, und nur eines kann sie nutzen. wenn dieses Journal nicht mehr sichert, schalte sie unter Sicherung wieder ein.\n\nk113 = neues Journal starten\n\nk114 = dein Journal in { $path } stoppt und bleibt dort, unver\u00e4ndert. als N\u00e4chstes beginnt die Ersteinrichtung, in der du aus einer Sicherung wiederherstellen kannst.\n\nk115 = ein neues Journal starten?\n\nk116 = dein Journal stoppt und bleibt in seinem Ordner, unver\u00e4ndert. w\u00e4hrend der Ersteinrichtung kannst du aus einer Sicherung wiederherstellen, und du kannst hier zu diesem zur\u00fcckkehren.\n\nk117 = wechseln\n\nk118 = dein Journal in { $path } stoppt und bleibt dort, unver\u00e4ndert. du kannst hier zu ihm zur\u00fcckkehren.\n\nk119 = zum Journal in { $path } wechseln?\n\nk120 = zu diesem Journal wechseln\n\nk121 = lass uns dein Journal auf diesem PC erstellen\n\nk122 = Dashboard-PIN l\u00f6schen\n\nk123 = deine Erinnerungen bleiben in deinem Journal. das Dashboard \u00f6ffnet sich auf jedem Ger\u00e4t ohne PIN.\n\nk124 = PIN l\u00f6schen\n\nk125 = die Dashboard-PIN konnte nicht gel\u00f6scht werden. versuch es noch einmal.\n\nk126 = Dashboard-PIN ist aus.\n\nk127 = Dashboard-PIN l\u00f6schen?\n\nk128 = dein Journal, noch nicht eingerichtet\n\nk129 = { $first }, { $second }\u202f\u00b7\u202f{ $words }\n\nk130 = dein\u00b7Journal\n\nk131 = die mark deines Journals, gerade nicht verf\u00fcgbar\n\nk132 = mark\u00b7nicht verf\u00fcgbar\n\nk133 = wird heruntergeladen\u2026\n\nk134 = repariere die Journal-App oder installiere sie neu, dann starte dein Journal neu.\n\nk135 = dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk schlie\u00dfen? jedes Ger\u00e4t, das gerade \u00fcber dein Netzwerk verbunden ist, wird getrennt.\n\nk136 = f\u00fcr Ger\u00e4te in deinem Netzwerk schlie\u00dfen\n\nk137 = f\u00fcr Ger\u00e4te in deinem Netzwerk geschlossen\n\nk138 = die solstone-App auf diesem PC kann von hier aus weiterhin koppeln, und ein anderes Ger\u00e4t auch, sobald dein privates Netzwerk an ist. um ein Telefon oder einen anderen Computer \u00fcber dein eigenes Netzwerk zu koppeln, \u00f6ffne dein Journal daf\u00fcr.\n\nk139 = die solstone-App auf diesem PC kann sich weiterhin von hier aus koppeln. sobald dein privates Netzwerk aktiv ist, kann das auch ein anderes Ger\u00e4t. \u00f6ffne dein Journal f\u00fcr dein eigenes Netzwerk, wenn du dar\u00fcber ein Telefon oder einen anderen Computer koppeln willst. Windows fragt dann m\u00f6glicherweise, ob journal das Netzwerk nutzen darf. bei einem Standardkonto muss das ein Administrator erlauben.\n\nk140 = es lie\u00df sich nicht \u00e4ndern, ob dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk offen ist. versuch es noch einmal.\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = Ger\u00e4te k\u00f6nnen dein Journal gerade nicht erreichen.\n\nk143 = f\u00fcr Ger\u00e4te in deinem Netzwerk offen\n\nk144 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" an ist.\n\nk145 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" an ist. wenn Windows nicht gefragt hat und ein Ger\u00e4t dein Journal noch immer nicht erreichen kann, blockiert m\u00f6glicherweise eine fr\u00fchere Einstellung in Windows die App journal. ein Administrator kann den Zugriff unter Windows-Sicherheit \u203a Firewall & Netzwerkschutz \u203a Zugriff von App durch Firewall zulassen erlauben.\n\nk146 = f\u00fcr Ger\u00e4te in deinem Netzwerk \u00f6ffnen\n\nk147 = Ger\u00e4te im selben Netzwerk k\u00f6nnen sich direkt mit deinem Journal koppeln.\n\nk148 = Ger\u00e4te im selben Netzwerk k\u00f6nnen sich direkt mit deinem Journal koppeln. wenn Windows nicht gefragt hat und ein Ger\u00e4t dein Journal noch immer nicht erreichen kann, blockiert m\u00f6glicherweise eine fr\u00fchere Einstellung in Windows die App journal. ein Administrator kann den Zugriff unter Windows-Sicherheit \u203a Firewall & Netzwerkschutz \u203a Zugriff von App durch Firewall zulassen erlauben.\n\nk149 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" aktiv ist. wenn du die Option im Bereich Agenten deines Journals ausschaltest, schlie\u00dft sich der Zugang f\u00fcr diese Ger\u00e4te.\n\nk150 = dein Journal bleibt f\u00fcr Ger\u00e4te in deinem Netzwerk offen, solange \"Agenten in deinem Netzwerk\" aktiv ist. wenn du die Option im Bereich Agenten deines Journals ausschaltest, schlie\u00dft sich der Zugang f\u00fcr diese Ger\u00e4te. wenn Windows nicht gefragt hat und ein Ger\u00e4t dein Journal noch immer nicht erreichen kann, blockiert m\u00f6glicherweise eine fr\u00fchere Einstellung in Windows die App journal. ein Administrator kann den Zugriff unter Windows-Sicherheit \u203a Firewall & Netzwerkschutz \u203a Zugriff von App durch Firewall zulassen erlauben.\n\nk151 = nie verbunden\n\nk152 = nie verbunden \u00b7 gekoppelt { $date }\n\nk153 = Sicherung \u00f6ffnen\n\nk154 = Ersteinrichtungsseite \u00f6ffnen\n\nk155 = neuen Kopplungslink \u00f6ffnen\n\nk156 = dein Journal \u00f6ffnen\n\nk157 = auf einem Computer l\u00e4uft jeweils nur ein Journal, und ein anderes Konto hier l\u00e4sst sein eigenes laufen. deins kann starten, sobald dieses Konto sein Journal stoppt oder sich abmeldet.\n\nk158 = das Journal eines anderen Kontos l\u00e4uft auf diesem Computer\n\nk159 = die solstone-App auf diesem PC koppeln\n\nk160 = fertig\n\nk161 = \"{ $label }\" kann dein Journal jetzt erreichen\n\nk162 = ein neues Ger\u00e4t kann dein Journal jetzt erreichen\n\nk163 = pr\u00fcfe auf dem anderen Ger\u00e4t, ob es dieselbe mark zeigt, und antworte dann dort. hast du es nicht gekoppelt?\n\nk164 = pr\u00fcfe auf dem anderen Ger\u00e4t, ob es dieselbe mark zeigt, und antworte dann dort. es kann dein Journal von \u00fcberall erreichen. hast du es nicht gekoppelt?\n\nk165 = wenn die solstone-App dich fragt, pr\u00fcfe, ob sie dieselbe mark zeigt, und antworte dann dort. hast du es nicht gekoppelt?\n\nk166 = dieses Ger\u00e4t konnte nicht entkoppelt werden. versuch es noch einmal, oder entferne es unter Ger\u00e4te.\n\nk167 = entkoppelt. das Ger\u00e4t kann dein Journal nicht erreichen, bis es wieder gekoppelt ist.\n\nk168 = dieses Ger\u00e4t entkoppeln\n\nk169 = dein Journal ist f\u00fcr Ger\u00e4te in deinem Netzwerk geschlossen, deshalb kann ein anderes Ger\u00e4t es noch nicht direkt erreichen. \u00f6ffne dein Journal f\u00fcr Ger\u00e4te in deinem Netzwerk, oder schalte dein privates Netzwerk ein, um von \u00fcberall zu koppeln. die solstone-App auf diesem PC kann weiterhin koppeln.\n\nk170 = Kopplungscode\n\nk171 = die Kopplung konnte nicht ge\u00f6ffnet werden\n\nk172 = scanne diesen Code oder \u00f6ffne den Kopplungslink auf dem Ger\u00e4t, das du hinzuf\u00fcgen willst.\n\nk173 = Kopplung wird ge\u00f6ffnet\u2026\n\nk174 = dieser Kopplungslink funktioniert nur f\u00fcr die solstone-App auf diesem PC. er ist kopiert, f\u00fcge ihn also in die solstone-App ein, um zu koppeln.\n\nk175 = dieser Kopplungslink funktioniert nur f\u00fcr die solstone-App auf diesem PC. kopiere ihn und f\u00fcge ihn dann in die solstone-App ein, um zu koppeln.\n\nk176 = Sicherung\n\nk177 = Ger\u00e4te\n\nk178 = Start\n\nk179 = Ort\n\nk180 = Laufzustand\n\nk181 = Autostart\n\nk182 = Aktualisierungen\n\nk183 = Peer-Journale\n\nk184 = journal beenden\n\nk185 = dein Journal wird gestoppt\u2026\n\nk186 = schalte dein privates Netzwerk in deinem Journal ein \u2192\n\nk187 = entfernen\n\nk188 = { $name } verliert den Zugriff auf dein Journal. du kannst es sp\u00e4ter wieder koppeln.\n\nk189 = dieses Ger\u00e4t konnte nicht entfernt werden\n\nk190 = { $name } entfernen?\n\nk191 = neu starten\n\nk192 = Laufzustand \u2192\n\nk193 = die solstone-App\n\nk194 = l\u00e4uft auf diesem PC. dein Mikrofon, dein Bildschirm und dein Computerton bleiben jeweils aus, bis du sie einschaltest.\n\nk195 = dein Journal\n\nk196 = was hier eingerichtet wird\n\nk197 = Journalordner\n\nk198 = dieser Ordner \u00fcberschneidet sich mit einem anderen Journal auf diesem PC. w\u00e4hle einen anderen Ordner.\n\nk199 = alles, was dein Journal beh\u00e4lt, bleibt in diesem Ordner, auf diesem PC.\n\nk200 = wo dein Journal liegt\n\nk201 = zum Journal in { $path } zur\u00fcckgehen\n\nk202 = dein Journal\n\nk203 = liegt auf diesem PC und beh\u00e4lt alles, was hineingeht.\n\nk204 = Anfragen an das Modell bleiben auf diesem PC. \"fortfahren\" startet den Download.\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = auf diesem PC\n\nk209 = aus einer Sicherung wiederherstellen\n\nk210 = startet automatisch, nachdem du dich an diesem PC angemeldet hast.\n\nk211 = Ersteinrichtung starten\n\nk212 = Schritt { $n } von 8\n\nk213 = die Ersteinrichtung wurde gestoppt, bevor sie fertig war.\n\nk214 = das kann eine Minute dauern.\n\nk215 = dein Journal bleibt auf diesem PC, egal, was du w\u00e4hlst. das entscheidet nur, wo das Denken stattfindet.\n\nk216 = Denken\n\nk217 = hilft deinem Journal zu verstehen, was es beh\u00e4lt. du w\u00e4hlst w\u00e4hrend der Ersteinrichtung oder sp\u00e4ter, wo.\n\nk218 = wo findet das Denken statt?\n\nk219 = dein Journal wird eingerichtet\n\nk220 = im Datei-Explorer anzeigen\n\nk221 = Start bei der Anmeldung fehlgeschlagen\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value }\u00a0GB\n\nk224 = { $value }\u00a0KB\n\nk225 = { $value }\u00a0MB\n\nk226 = { $value }\u00a0TB\n\nk227 = starten\n\nk228 = Journal bei der Anmeldung starten\n\nk229 = Autostart\n\nk230 = der Status des Journals lie\u00df sich nicht lesen\n\nk231 = das Modell wird eingerichtet\n\nk232 = dieser PC wird gepr\u00fcft\n\nk233 = Modelle werden heruntergeladen\n\nk234 = dein Journal wird vorbereitet\n\nk235 = dein Journal wird gestartet\n\nk236 = stoppen\n\nk237 = journal\n\nk238 = erneut versuchen\n\nk239 = unbekannt\n\nk240 = unbenanntes Ger\u00e4t\n\nk241 = couldn't complete that update action. try again.\n\nk242 = automatisch nach Aktualisierungen suchen\n\nk243 = Aktualisierungen im Hintergrund herunterladen\n\nk244 = automatische Aktualisierungen\n\nk245 = die Journal-App wird sie im Hintergrund herunterladen, wenn diese Verbindung es erlaubt.\n\nk246 = Version { $target } ist verf\u00fcgbar\n\nk247 = erneut pr\u00fcfen\n\nk248 = jetzt pr\u00fcfen\n\nk249 = wird gepr\u00fcft\u2026\n\nk250 = Version { $downloaded } ist heruntergeladen. es wird nach einer neueren gesucht\u2026\n\nk251 = jeden Tag\n\nk252 = diese Verbindung ist getaktet, deshalb wartet der Download.\n\nk253 = diese Verbindung erlaubt keinen Hintergrunddownload. der Download wartet deshalb.\n\nk254 = diese Verbindung ist im Roaming, deshalb wartet der Download.\n\nk255 = es ist unklar, ob diese Verbindung Hintergrunddownloads erlaubt. deshalb wartet der Download.\n\nk256 = herunterladen\n\nk257 = Version { $downloaded } bleibt heruntergeladen, bis die neue fertig ist.\n\nk258 = { $target } wird heruntergeladen\n\nk259 = das Journal konnte die Pr\u00fcfung nicht abschlie\u00dfen.\n\nk260 = das Journal konnte die Pr\u00fcfung nicht abschlie\u00dfen. die heruntergeladene Aktualisierung ist noch hier.\n\nk261 = die Pr\u00fcfung ist nicht gelungen\n\nk262 = der Download wurde nicht fertig.\n\nk263 = der Download wurde nicht fertig. Version { $downloaded } ist noch heruntergeladen.\n\nk264 = der Download ist nicht gelungen\n\nk265 = die heruntergeladene Aktualisierung ist noch hier. das Journal installiert sie beim n\u00e4chsten Start der Journal-App.\n\nk266 = die heruntergeladene Aktualisierung ist nicht mehr verf\u00fcgbar. such erneut nach einer Aktualisierung.\n\nk267 = die Aktualisierung wurde nicht abgeschlossen\n\nk268 = die Aktualisierung konnte nicht starten. die heruntergeladene Aktualisierung ist noch hier.\n\nk269 = die Aktualisierung ist nicht gestartet\n\nk270 = journal { $version }\n\nk271 = wie oft\n\nk272 = jetzt installieren\n\nk273 = die Journal-App wendet die Aktualisierung an.\n\nk274 = { $downloaded } wird installiert\n\nk275 = gerade eben\n\nk276 = zuletzt gepr\u00fcft { $relative }\n\nk277 = jeden Monat\n\nk278 = noch nie nach Aktualisierungen gesucht\n\nk279 = keine Nutzungsdaten werden gesendet. eine Pr\u00fcfung ruft die Versionsliste ab. ein Hintergrunddownload l\u00e4uft nur bei einer uneingeschr\u00e4nkten Verbindung.\n\nk280 = Version { $downloaded } ist heruntergeladen. das Journal installiert sie beim n\u00e4chsten Start der Journal-App.\n\nk281 = Pr\u00fcfung wiederholen\n\nk282 = Download wiederholen\n\nk283 = dieser Build kann nicht von selbst nach Aktualisierungen suchen.\n\nk284 = Aktualisierungen sind nicht verf\u00fcgbar\n\nk285 = das Journal ist auf dem neuesten Stand\n\nk286 = jede Woche\n\nk287 = was passiert ist\n\nk288 = deine Ger\u00e4te\n\n",
"it": "k0 = abbina un dispositivo\n\nk1 = apri un terminale\n\nk2 = non si \u00e8 spostato niente. il tuo diario \u00e8 sempre stato qui.\n\nk3 = il backup tiene al sicuro il tuo diario. configuralo dal tuo diario.\n\nk4 = backup\n\nk5 = solstone\n\nk6 = il tuo browser non si \u00e8 aperto.\n\nk7 = quando hai finito, questa finestra passa al passaggio successivo.\n\nk8 = termina la configurazione iniziale nel tuo browser\n\nk9 = annulla\n\nk10 = scegli\n\nk11 = chiudi\n\nk12 = questo \u00e8 il tuo diario\n\nk13 = continua\n\nk14 = continua nell'app di solstone\n\nk15 = copiato \u2713\n\nk16 = copiato\n\nk17 = copia\n\nk18 = non \u00e8 stato possibile copiare. seleziona il testo e copialo.\n\nk19 = copia il link di abbinamento\n\nk20 = scade tra { $time }\n\nk21 = abbina un dispositivo e entra nel tuo diario.\n\nk22 = ancora nessun dispositivo\n\nk23 = non \u00e8 stato possibile caricare i tuoi dispositivi\n\nk24 = caricamento dei dispositivi in corso\u2026\n\nk25 = avvia il diario, poi riprova.\n\nk26 = il tuo diario non \u00e8 in esecuzione\n\nk27 = un altro diario\n\nk28 = dispositivi\n\nk29 = spazio occupato\n\nk30 = non in esecuzione\n\nk31 = non in esecuzione\n\nk32 = in esecuzione\n\nk33 = avvio in corso\u2026\n\nk34 = fermato\n\nk35 = arresto in corso\u2026\n\nk36 = scarica l'app di solstone per windows\n\nk37 = { $done } di { $total }\n\nk38 = task_installed deve essere un booleano\n\nk39 = il diario non ha detto perch\u00e9\n\nk40 = non \u00e8 stato possibile eseguire { \"solstone journal\" }: { $error }\n\nk41 = quel scaricamento non \u00e8 quello sullo schermo\n\nk42 = intento di flusso sconosciuto { $intent }\n\nk43 = quella cartella non c'\u00e8\n\nk44 = scegli dove si trova il tuo diario\n\nk45 = la configurazione iniziale \u00e8 gi\u00e0 iniziata nell'app di solstone. aprila per completarla.\n\nk46 = non \u00e8 stato possibile saltare la configurazione iniziale dell'app. esci dall'app del diario e riaprila per controllare la configurazione iniziale.\n\nk47 = non \u00e8 stato possibile continuare nell'app di solstone. riprova.\n\nk48 = l'immagine dell'icona non \u00e8 in byte\n\nk49 = troppe immagini di icona\n\nk50 = non ci sono immagini di icona\n\nk51 = non c'\u00e8 un'immagine di icona\n\nk52 = nessuna dimensione di icona\n\nk53 = l'immagine di icona da { $side } px non \u00e8 un PNG da { $side } px\n\nk54 = dimensione di icona inattesa { $side }\n\nk55 = quello non \u00e8 l'indirizzo del tuo diario\n\nk56 = il diario non risponde\n\nk57 = il tuo diario ha risposto { $status }\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = quella marca non \u00e8 quella sullo schermo\n\nk60 = un'altra azione \u00e8 gi\u00e0 in corso. attendi che finisca, poi riprova.\n\nk61 = l'app non apre quella pagina\n\nk62 = quello non \u00e8 un link di abbinamento\n\nk63 = manca il parametro \"on\"\n\nk64 = non \u00e8 stato possibile salvare l'elenco dei tuoi diari. controlla il file delle impostazioni dell'app e riprova.\n\nk65 = destinazione di reindirizzamento inattesa\n\nk66 = richiesta sconosciuta { $command }\n\nk67 = { $method } { $path } non \u00e8 una route del diario che l'app usa\n\nk68 = a questo PC manca Microsoft Edge WebView2 Runtime. installa WebView2 Runtime da Microsoft, poi riapri journal.\n\nk69 = le azioni native di configurazione iniziale non sono disponibili in questa build\n\nk70 = termina la configurazione iniziale nell'app di solstone prima di cambiare diario.\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = JSON dei testi di configurazione non valido: { $error }\n\nk73 = la sequenza di configurazione iniziale non \u00e8 disponibile in questa build\n\nk74 = avvio della configurazione non riuscito: { $error }\n\nk75 = non \u00e8 stato possibile leggere lo stato di configurazione iniziale del diario\n\nk76 = la configurazione iniziale non \u00e8 finita\n\nk77 = la configurazione iniziale non \u00e8 finita: { $error }\n\nk78 = windows non \u00e8 riuscito ad aprire { $target }\n\nk79 = couldn't open that folder.\n\nk80 = non \u00e8 stato possibile aprire l'elenco delle app di avvio (errore di windows { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = non \u00e8 stato possibile modificare l'elenco delle app di avvio (errore di windows { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = il diario non ha riportato nessuno stato\n\nk85 = schema di stato inatteso { $schema }\n\nk86 = non \u00e8 stato possibile salvare questo passo. riprova.\n\nk87 = non \u00e8 stato possibile aprire un terminale: { $error }\n\nk88 = scelta di ragionamento sconosciuta\n\nk89 = il ragionamento in locale non \u00e8 disponibile su questo dispositivo\n\nk90 = non \u00e8 stato possibile aprire la finestra dell'app del diario.{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = stato\n\nk93 = in esecuzione\n\nk94 = questa app mantiene in funzione il tuo diario su questo PC. il diario vero e proprio si apre nel tuo browser.\n\nk95 = il tuo diario, a colpo d'occhio\n\nk96 = diario trovato\n\nk97 = ultima connessione: { $relative }\n\nk98 = ultima connessione: proprio ora\n\nk99 = ultima connessione: proprio ora \u00b7 abbinato: { $date }\n\nk100 = ultima connessione: { $relative } \u00b7 abbinato: { $date }\n\nk101 = ultima connessione sconosciuta\n\nk102 = ultima connessione sconosciuta \u00b7 abbinato: { $date }\n\nk103 = apri un nuovo link di abbinamento per abbinare un dispositivo.\n\nk104 = link di abbinamento scaduto\n\nk105 = posizione\n\nk106 = per cambiare diario, completa la configurazione iniziale nell'app di solstone oppure salta quel passaggio. puoi abbinare l'app pi\u00f9 tardi in dispositivi.\n\nk107 = salta la configurazione iniziale dell'app\n\nk108 = la configurazione iniziale si ferma.\n\nk109 = se ripristini l\u00ec il backup di questo diario, il nuovo diario ne prende in carico la gestione. questo diario smette di fare il backup finch\u00e9 non lo riattivi.\n\nk110 = altri diari su questo PC\n\nk111 = entrambi hanno la stessa marca, cos\u00ec i tuoi dispositivi si connettono a quello che \u00e8 in esecuzione.\n\nk112 = quello in { $path } condivide questo backup cifrato operato da sol pbc, e solo uno pu\u00f2 usarlo. se questo diario smette di fare il backup, attivalo di nuovo in backup.\n\nk113 = avvia un nuovo diario\n\nk114 = il tuo diario in { $path } si ferma e resta l\u00ec, invariato. poi inizia la configurazione iniziale, dove puoi ripristinare da un backup.\n\nk115 = avviare un nuovo diario?\n\nk116 = il tuo diario si ferma e resta invariato nella sua cartella. durante la configurazione iniziale puoi ripristinare da un backup. puoi tornare a questo diario da qui.\n\nk117 = passa\n\nk118 = il tuo diario in { $path } si ferma e resta l\u00ec, invariato. puoi tornare a questo diario da qui.\n\nk119 = passare al diario in { $path }?\n\nk120 = passa a questo diario\n\nk121 = creiamo il tuo diario su questo PC\n\nk122 = rimuovi PIN del pannello\n\nk123 = i tuoi ricordi restano nel tuo diario. il pannello si aprir\u00e0 senza PIN su ogni dispositivo.\n\nk124 = rimuovi PIN\n\nk125 = non \u00e8 stato possibile rimuovere il PIN del pannello. riprova.\n\nk126 = il PIN del pannello \u00e8 disattivo.\n\nk127 = rimuovere il PIN del pannello?\n\nk128 = il tuo diario, non ancora configurato\n\nk129 = { $first }, { $second }\u202f\u00b7\u202f{ $words }\n\nk130 = tuo\u00b7diario\n\nk131 = la marca del tuo diario, non disponibile in questo momento\n\nk132 = marca\u00b7non disponibile\n\nk133 = download in corso\u2026\n\nk134 = ripara o reinstalla l'app del diario, poi riavvia il tuo diario.\n\nk135 = chiudere il tuo diario ai dispositivi sulla tua rete? qualsiasi dispositivo connesso ora sulla tua rete si disconnetter\u00e0.\n\nk136 = chiudi ai dispositivi sulla tua rete\n\nk137 = chiuso ai dispositivi sulla tua rete\n\nk138 = l'app di solstone su questo PC pu\u00f2 ancora abbinarsi da qui. anche un altro dispositivo pu\u00f2 farlo quando la tua rete privata \u00e8 attiva. per abbinare un telefono o un altro computer tramite la tua rete, apri il diario ai dispositivi su quella rete.\n\nk139 = l'app di solstone su questo PC pu\u00f2 ancora abbinarsi da qui. anche un altro dispositivo pu\u00f2 farlo quando la tua rete privata \u00e8 attiva. per abbinare un telefono o un altro computer tramite la tua rete, apri il diario ai dispositivi su quella rete. windows potrebbe chiederti se journal pu\u00f2 usare la rete. con un account standard, deve autorizzarlo un amministratore.\n\nk140 = non \u00e8 stato possibile modificare l'accesso al tuo diario per i dispositivi sulla tua rete. riprova.\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = i dispositivi non possono connettersi al tuo diario in questo momento.\n\nk143 = aperto ai dispositivi sulla tua rete\n\nk144 = il tuo diario resta aperto ai dispositivi sulla tua rete mentre \"agenti sulla tua rete\" \u00e8 attivo.\n\nk145 = il tuo diario resta aperto ai dispositivi sulla tua rete mentre \"agenti sulla tua rete\" \u00e8 attivo. se windows non ti ha chiesto il permesso e un dispositivo continua a non riuscire a connettersi al tuo diario, \u00e8 possibile che una scelta precedente in windows blocchi journal. un amministratore pu\u00f2 consentire l'accesso in Sicurezza di Windows \u203a Firewall & protezione rete \u203a Consenti app tramite firewall.\n\nk146 = apri ai dispositivi sulla tua rete\n\nk147 = i dispositivi sulla stessa rete possono abbinarsi direttamente con il tuo diario.\n\nk148 = i dispositivi sulla stessa rete possono abbinarsi direttamente con il tuo diario. se windows non ti ha chiesto il permesso e un dispositivo continua a non riuscire a connettersi al tuo diario, \u00e8 possibile che una scelta precedente in windows blocchi journal. un amministratore pu\u00f2 consentire l'accesso in Sicurezza di Windows \u203a Firewall & protezione rete \u203a Consenti app tramite firewall.\n\nk149 = il tuo diario resta aperto ai dispositivi sulla tua rete finch\u00e9 \"agenti sulla tua rete\" \u00e8 attivo. l'accesso si chiude quando disattivi l'opzione nella sezione agenti del diario.\n\nk150 = il tuo diario resta aperto ai dispositivi sulla tua rete finch\u00e9 \"agenti sulla tua rete\" \u00e8 attivo. l'accesso si chiude quando disattivi l'opzione nella sezione agenti del diario. se windows non ti ha chiesto il permesso e un dispositivo continua a non riuscire a connettersi al tuo diario, \u00e8 possibile che una scelta precedente in windows blocchi journal. un amministratore pu\u00f2 consentire l'accesso in Sicurezza di Windows \u203a Firewall & protezione rete \u203a Consenti app tramite firewall.\n\nk151 = mai connesso\n\nk152 = mai connesso \u00b7 abbinato { $date }\n\nk153 = apri il backup\n\nk154 = apri la pagina di configurazione iniziale\n\nk155 = apri un nuovo link di abbinamento\n\nk156 = apri il tuo diario\n\nk157 = su un computer pu\u00f2 funzionare un solo diario alla volta. qui un altro account ha gi\u00e0 avviato il suo. il tuo potr\u00e0 avviarsi quando chi usa quell'account fermer\u00e0 il diario o uscir\u00e0 dalla sessione di windows.\n\nk158 = il diario di un altro account \u00e8 in esecuzione su questo computer\n\nk159 = abbina l'app di solstone su questo PC\n\nk160 = fatto\n\nk161 = \"{ $label }\" ora pu\u00f2 connettersi al tuo diario\n\nk162 = un nuovo dispositivo ora pu\u00f2 connettersi al tuo diario\n\nk163 = su quel dispositivo, controlla che mostri la stessa marca, poi rispondi l\u00ec. non l'hai abbinato?\n\nk164 = su quel dispositivo, controlla che mostri la stessa marca, poi rispondi l\u00ec. pu\u00f2 connettersi al tuo diario da qualsiasi luogo. non l'hai abbinato?\n\nk165 = se l'app di solstone chiede, controlla che mostri la stessa marca, poi rispondi l\u00ec. non l'hai abbinato?\n\nk166 = non \u00e8 stato possibile dissociare questo dispositivo. riprova, oppure rimuovilo da dispositivi.\n\nk167 = dissociato. il dispositivo non pu\u00f2 connettersi al tuo diario finch\u00e9 non viene abbinato di nuovo.\n\nk168 = dissocia questo dispositivo\n\nk169 = il tuo diario \u00e8 chiuso ai dispositivi sulla tua rete, quindi un altro dispositivo non pu\u00f2 ancora connettersi direttamente a esso. apri il tuo diario ai dispositivi sulla tua rete, oppure attiva la tua rete privata per abbinare da qualsiasi luogo. l'app di solstone su questo PC pu\u00f2 ancora abbinarsi.\n\nk170 = codice di abbinamento\n\nk171 = impossibile aprire l'abbinamento\n\nk172 = scansiona questo codice o apri il link di abbinamento sul dispositivo che vuoi aggiungere.\n\nk173 = apertura dell'abbinamento in corso\u2026\n\nk174 = questo link di abbinamento funziona solo per l'app di solstone su questo PC. \u00e8 copiato, quindi incollalo nell'app di solstone per abbinare.\n\nk175 = questo link di abbinamento funziona solo per l'app di solstone su questo PC. copialo, poi incollalo nell'app di solstone per abbinare.\n\nk176 = backup\n\nk177 = dispositivi\n\nk178 = inizio\n\nk179 = posizione\n\nk180 = stato di esecuzione\n\nk181 = avvio\n\nk182 = aggiornamenti\n\nk183 = diari pari\n\nk184 = esci da journal\n\nk185 = arresto del tuo diario in corso\u2026\n\nk186 = attiva la tua rete privata nel tuo diario \u2192\n\nk187 = rimuovi\n\nk188 = { $name } perde l'accesso al tuo diario. puoi abbinarlo di nuovo pi\u00f9 tardi.\n\nk189 = non \u00e8 stato possibile rimuovere questo dispositivo\n\nk190 = rimuovi { $name }?\n\nk191 = riavvia\n\nk192 = stato di esecuzione \u2192\n\nk193 = l'app di solstone\n\nk194 = \u00e8 in esecuzione su questo PC. il tuo microfono, il tuo schermo e l'audio del tuo computer restano disattivi finch\u00e9 non li attivi.\n\nk195 = il tuo diario\n\nk196 = che cosa configura\n\nk197 = cartella del diario\n\nk198 = questa cartella si sovrappone a quella di un altro diario su questo PC. scegli un'altra cartella.\n\nk199 = tutto ci\u00f2 che il tuo diario tiene resta in questa cartella, su questo PC.\n\nk200 = dove si trova il tuo diario\n\nk201 = torna al diario in { $path }\n\nk202 = il tuo diario\n\nk203 = si trova su questo PC e tiene tutto ci\u00f2 che ci entra.\n\nk204 = le richieste al modello restano su questo PC. \"continua\" avvia il download.\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = su questo PC\n\nk209 = ripristina da un backup\n\nk210 = si avvia automaticamente dopo che accedi a questo PC.\n\nk211 = avvia la configurazione iniziale\n\nk212 = passo { $n } di 8\n\nk213 = la configurazione iniziale si \u00e8 fermata prima di finire.\n\nk214 = pu\u00f2 volerci un minuto.\n\nk215 = il tuo diario resta su questo PC qualunque cosa tu scelga. questo decide solo dove avviene il ragionamento.\n\nk216 = ragionamento\n\nk217 = aiuta il tuo diario a dare un senso a ci\u00f2 che tiene. scegli dove, durante la configurazione iniziale o pi\u00f9 tardi.\n\nk218 = dove avviene il ragionamento?\n\nk219 = configurazione del tuo diario in corso\n\nk220 = mostra in Esplora file\n\nk221 = avvio all'accesso non riuscito\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value }\u00a0GB\n\nk224 = { $value }\u00a0KB\n\nk225 = { $value }\u00a0MB\n\nk226 = { $value }\u00a0TB\n\nk227 = avvia\n\nk228 = avvia il diario quando accedi\n\nk229 = avvio\n\nk230 = non \u00e8 stato possibile leggere lo stato del diario\n\nk231 = configurazione del modello in corso\n\nk232 = controllo di questo PC in corso\n\nk233 = download dei modelli in corso\n\nk234 = preparazione del tuo diario in corso\n\nk235 = avvio del tuo diario in corso\n\nk236 = ferma\n\nk237 = journal\n\nk238 = riprova\n\nk239 = sconosciuto\n\nk240 = dispositivo senza nome\n\nk241 = couldn't complete that update action. try again.\n\nk242 = cerca aggiornamenti automaticamente\n\nk243 = scarica gli aggiornamenti in secondo piano\n\nk244 = aggiornamenti automatici\n\nk245 = l'app del diario lo scaricher\u00e0 in secondo piano quando questa connessione lo consente.\n\nk246 = la versione { $target } \u00e8 disponibile\n\nk247 = controlla di nuovo\n\nk248 = controlla ora\n\nk249 = controllo in corso\u2026\n\nk250 = la versione { $downloaded } \u00e8 stata scaricata. ricerca di una versione pi\u00f9 recente in corso\u2026\n\nk251 = ogni giorno\n\nk252 = questa connessione \u00e8 a consumo, quindi lo scaricamento \u00e8 in attesa.\n\nk253 = questa connessione non consente il download in secondo piano. il download resta in attesa.\n\nk254 = questa connessione \u00e8 in roaming, quindi il download \u00e8 in attesa.\n\nk255 = non \u00e8 chiaro se la connessione consenta i download in secondo piano. il download resta in attesa.\n\nk256 = scarica\n\nk257 = la versione { $downloaded } resta scaricata finch\u00e9 il download della nuova versione non \u00e8 completo.\n\nk258 = download di { $target } in corso\n\nk259 = il diario non \u00e8 riuscito a finire il controllo.\n\nk260 = il diario non \u00e8 riuscito a finire il controllo. l'aggiornamento scaricato \u00e8 ancora qui.\n\nk261 = il controllo non \u00e8 riuscito\n\nk262 = il download non \u00e8 stato completato.\n\nk263 = il download non \u00e8 stato completato. la versione { $downloaded } \u00e8 ancora scaricata.\n\nk264 = il download non \u00e8 riuscito\n\nk265 = l'aggiornamento scaricato \u00e8 ancora qui. il diario lo installa al prossimo avvio dell'app del diario.\n\nk266 = l'aggiornamento scaricato non \u00e8 pi\u00f9 disponibile. controlla di nuovo se ci sono aggiornamenti.\n\nk267 = l'aggiornamento non \u00e8 finito\n\nk268 = non \u00e8 stato possibile avviare l'aggiornamento. l'aggiornamento scaricato \u00e8 ancora qui.\n\nk269 = l'aggiornamento non si \u00e8 avviato\n\nk270 = journal\u00a0{ $version }\n\nk271 = ogni quanto\n\nk272 = installa ora\n\nk273 = l'app del diario sta applicando l'aggiornamento.\n\nk274 = installazione di { $downloaded } in corso\n\nk275 = proprio ora\n\nk276 = ultimo controllo { $relative }\n\nk277 = ogni mese\n\nk278 = aggiornamenti mai cercati\n\nk279 = non vengono inviati dati di utilizzo. un controllo recupera l'elenco delle versioni. uno scaricamento in secondo piano avviene solo su una connessione non limitata.\n\nk280 = la versione { $downloaded } \u00e8 scaricata. il diario la installa al prossimo avvio dell'app del diario.\n\nk281 = riprova il controllo\n\nk282 = riprova lo scaricamento\n\nk283 = questa build non pu\u00f2 cercare aggiornamenti da sola.\n\nk284 = gli aggiornamenti non sono disponibili\n\nk285 = il diario \u00e8 aggiornato\n\nk286 = ogni settimana\n\nk287 = cos'\u00e8 successo\n\nk288 = i tuoi dispositivi\n\n",
"te": "k0 = \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk1 = \u0c1f\u0c30\u0c4d\u0c2e\u0c3f\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk2 = \u0c0f\u0c2e\u0c40 \u0c24\u0c30\u0c32\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c42 \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c47 \u0c09\u0c02\u0c26\u0c3f.\n\nk3 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c15\u0c3e\u0c2a\u0c3e\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk4 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\n\nk5 = solstone\n\nk6 = \u0c2e\u0c40 \u0c2c\u0c4d\u0c30\u0c4c\u0c1c\u0c30\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c26\u0c41.\n\nk7 = \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c38\u0c3f\u0c28 \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c08 \u0c35\u0c3f\u0c02\u0c21\u0c4b \u0c24\u0c26\u0c41\u0c2a\u0c30\u0c3f \u0c26\u0c36\u0c15\u0c41 \u0c35\u0c46\u0c33\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk8 = \u0c2e\u0c40 \u0c2c\u0c4d\u0c30\u0c4c\u0c1c\u0c30\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2e\u0c41\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk9 = \u0c30\u0c26\u0c4d\u0c26\u0c41 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk10 = \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c02\u0c21\u0c3f\n\nk11 = \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk12 = \u0c07\u0c26\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk13 = \u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk14 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk15 = \u0c15\u0c3e\u0c2a\u0c40 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f \u2713\n\nk16 = \u0c15\u0c3e\u0c2a\u0c40 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk17 = \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk18 = \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c35\u0c1a\u0c28\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c3f \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk19 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk20 = { $time } \u0c32\u0c4b \u0c17\u0c21\u0c41\u0c35\u0c41 \u0c2e\u0c41\u0c17\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f\n\nk21 = \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c05\u0c26\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b \u0c1a\u0c47\u0c30\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk22 = \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c32\u0c47\u0c35\u0c41\n\nk23 = \u0c2e\u0c40 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c28\u0c41 \u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk24 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c3f\u2026\n\nk25 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk26 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk27 = \u0c2e\u0c30\u0c4b \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk28 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41\n\nk29 = \u0c21\u0c3f\u0c38\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b \u0c35\u0c3e\u0c21\u0c3f\u0c28 \u0c38\u0c4d\u0c25\u0c32\u0c02\n\nk30 = \u0c28\u0c21\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk31 = \u0c28\u0c21\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk32 = \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk33 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk34 = \u0c06\u0c17\u0c3f\u0c02\u0c26\u0c3f\n\nk35 = \u0c06\u0c17\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk36 = windows \u0c15\u0c4b\u0c38\u0c02 solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk37 = { $done } / { $total }\n\nk38 = task_installed \u0c2c\u0c42\u0c32\u0c3f\u0c2f\u0c28\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c21\u0c3e\u0c32\u0c3f\n\nk39 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c02\u0c26\u0c41\u0c15\u0c4b \u0c1a\u0c46\u0c2a\u0c4d\u0c2a\u0c32\u0c47\u0c26\u0c41\n\nk40 = { \"solstone journal\" } \u0c28\u0c21\u0c2a\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f: { $error }\n\nk41 = \u0c06 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c40\u0c28\u0c4d\u200c\u0c2a\u0c48 \u0c09\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c15\u0c3e\u0c26\u0c41\n\nk42 = \u0c2b\u0c4d\u0c32\u0c4b \u0c07\u0c02\u0c1f\u0c46\u0c02\u0c1f\u0c4d { $intent } \u0c17\u0c41\u0c30\u0c4d\u0c24\u0c3f\u0c02\u0c1a\u0c2c\u0c21\u0c32\u0c47\u0c26\u0c41\n\nk43 = \u0c06 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c32\u0c47\u0c26\u0c41\n\nk44 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c4b \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c02\u0c21\u0c3f\n\nk45 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c07\u0c2a\u0c4d\u0c2a\u0c1f\u0c3f\u0c15\u0c47 \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk46 = \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c26\u0c3e\u0c1f\u0c35\u0c47\u0c2f\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c1f\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c15\u0c4d\u0c35\u0c3f\u0c1f\u0c4d \u0c1a\u0c47\u0c38\u0c3f \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk47 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk48 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c02 \u0c2c\u0c48\u0c1f\u0c4d\u200c\u0c32 \u0c30\u0c42\u0c2a\u0c02\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk49 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c3e\u0c32\u0c41 \u0c0e\u0c15\u0c4d\u0c15\u0c41\u0c35\n\nk50 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c3e\u0c32\u0c41 \u0c32\u0c47\u0c35\u0c41\n\nk51 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk52 = \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c2a\u0c30\u0c3f\u0c2e\u0c3e\u0c23\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk53 = { $side } px \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c3f\u0c24\u0c4d\u0c30\u0c02 { $side } px PNG \u0c15\u0c3e\u0c26\u0c41\n\nk54 = \u0c0a\u0c39\u0c3f\u0c02\u0c1a\u0c28\u0c3f \u0c10\u0c15\u0c3e\u0c28\u0c4d \u0c2a\u0c30\u0c3f\u0c2e\u0c3e\u0c23\u0c02 { $side }\n\nk55 = \u0c05\u0c26\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c1a\u0c3f\u0c30\u0c41\u0c28\u0c3e\u0c2e\u0c3e \u0c15\u0c3e\u0c26\u0c41\n\nk56 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c21\u0c02 \u0c32\u0c47\u0c26\u0c41\n\nk57 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d { $status } \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c1a\u0c4d\u0c1a\u0c3f\u0c02\u0c26\u0c3f\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = \u0c06 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c40\u0c28\u0c4d\u200c\u0c2a\u0c48 \u0c09\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c15\u0c3e\u0c26\u0c41\n\nk60 = \u0c2e\u0c30\u0c4b \u0c1a\u0c30\u0c4d\u0c2f \u0c07\u0c2a\u0c4d\u0c2a\u0c1f\u0c3f\u0c15\u0c47 \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f. \u0c05\u0c26\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c2f\u0c4d\u0c2f\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk61 = \u0c06 \u0c2a\u0c47\u0c1c\u0c40 \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c47\u0c26\u0c3f \u0c15\u0c3e\u0c26\u0c41\n\nk62 = \u0c05\u0c26\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c15\u0c3e\u0c26\u0c41\n\nk63 = on \u0c2a\u0c30\u0c3e\u0c2e\u0c40\u0c1f\u0c30\u0c4d \u0c32\u0c47\u0c26\u0c41\n\nk64 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c38\u0c47\u0c35\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3e\u0c02. \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c32 \u0c2b\u0c48\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk65 = \u0c0a\u0c39\u0c3f\u0c02\u0c1a\u0c28\u0c3f \u0c30\u0c40\u0c21\u0c48\u0c30\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c17\u0c2e\u0c4d\u0c2f\u0c02\n\nk66 = \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c28\u0c3f \u0c05\u0c2d\u0c4d\u0c2f\u0c30\u0c4d\u0c25\u0c28 { $command }\n\nk67 = { $method } { $path } \u0c2f\u0c3e\u0c2a\u0c4d \u0c35\u0c3e\u0c21\u0c47 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c3e\u0c30\u0c4d\u0c17\u0c02 \u0c15\u0c3e\u0c26\u0c41\n\nk68 = \u0c08 PC \u0c32\u0c4b Microsoft Edge WebView2 Runtime \u0c32\u0c47\u0c26\u0c41. Microsoft \u0c28\u0c41\u0c02\u0c21\u0c3f WebView2 Runtime \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 journal \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk69 = \u0c08 \u0c2c\u0c3f\u0c32\u0c4d\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c25\u0c3e\u0c28\u0c3f\u0c15 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c30\u0c4d\u0c2f\u0c32\u0c41 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c35\u0c41\n\nk70 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c47 \u0c2e\u0c41\u0c02\u0c26\u0c41 solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c35\u0c1a\u0c28\u0c02 \u0c09\u0c28\u0c4d\u0c28 JSON \u0c1a\u0c46\u0c32\u0c4d\u0c32\u0c26\u0c41: { $error }\n\nk73 = \u0c08 \u0c2c\u0c3f\u0c32\u0c4d\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c15\u0c4d\u0c30\u0c2e\u0c02 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk74 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f: { $error }\n\nk75 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\u0c28\u0c3f \u0c1a\u0c26\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk76 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk77 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41: { $error }\n\nk78 = windows { $target } \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk79 = couldn't open that folder.\n\nk80 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41 (windows \u0c32\u0c4b\u0c2a\u0c02 { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e\u0c28\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41 (windows \u0c32\u0c4b\u0c2a\u0c02 { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u0c1a\u0c46\u0c2a\u0c4d\u0c2a\u0c32\u0c47\u0c26\u0c41\n\nk85 = \u0c0a\u0c39\u0c3f\u0c02\u0c1a\u0c28\u0c3f \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u0c38\u0c4d\u0c15\u0c40\u0c2e\u0c3e { $schema }\n\nk86 = \u0c08 \u0c26\u0c36\u0c28\u0c41 \u0c38\u0c47\u0c35\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk87 = \u0c1f\u0c30\u0c4d\u0c2e\u0c3f\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f: { $error }\n\nk88 = \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c28\u0c3f \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c02\u0c2a\u0c3f\u0c15\n\nk89 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c32\u0c4b\u0c15\u0c32\u0c4d \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk90 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c28 \u0c35\u0c3f\u0c02\u0c21\u0c4b \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f.{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\n\nk93 = \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk94 = \u0c08 \u0c2f\u0c3e\u0c2a\u0c4d \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c08 PC \u0c32\u0c4b \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c42 \u0c09\u0c02\u0c1a\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c2c\u0c4d\u0c30\u0c4c\u0c1c\u0c30\u0c4d\u200c\u0c32\u0c4b \u0c24\u0c46\u0c30\u0c41\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk95 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c12\u0c15\u0c4d\u0c15 \u0c1a\u0c42\u0c2a\u0c41\u0c32\u0c4b\n\nk96 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c4a\u0c30\u0c3f\u0c15\u0c3f\u0c02\u0c26\u0c3f\n\nk97 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: { $relative }\n\nk98 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c47\n\nk99 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c47 \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk100 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d: { $relative } \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk101 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c4b \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41\n\nk102 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c4b \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41 \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d: { $date }\n\nk103 = \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk104 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c17\u0c21\u0c41\u0c35\u0c41 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk105 = \u0c32\u0c4a\u0c15\u0c47\u0c37\u0c28\u0c4d\n\nk106 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c28\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f, solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f \u0c32\u0c47\u0c26\u0c3e \u0c06 \u0c26\u0c36\u0c28\u0c41 \u0c26\u0c3e\u0c1f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c35\u0c3f\u0c2d\u0c3e\u0c17\u0c02\u0c32\u0c4b \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk107 = \u0c2f\u0c3e\u0c2a\u0c4d \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c26\u0c3e\u0c1f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk108 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c06\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk109 = \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c47, \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c1a\u0c42\u0c38\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c38\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c02 \u0c06\u0c2a\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk110 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f \u0c07\u0c24\u0c30 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c41\n\nk111 = \u0c30\u0c46\u0c02\u0c21\u0c3f\u0c02\u0c1f\u0c3f\u0c15\u0c40 \u0c12\u0c15\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c09\u0c02\u0c26\u0c3f. \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c0f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c1f\u0c47 \u0c2e\u0c40 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c47 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c3e\u0c2f\u0c3f.\n\nk112 = { $path } \u0c32\u0c4b\u0c28\u0c3f\u0c26\u0c3f sol pbc \u0c28\u0c21\u0c3f\u0c2a\u0c47 \u0c08 \u0c0e\u0c28\u0c4d\u200c\u0c15\u0c4d\u0c30\u0c3f\u0c2a\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c38\u0c3f\u0c28 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f, \u0c12\u0c15\u0c1f\u0c47 \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c35\u0c3e\u0c21\u0c17\u0c32\u0c26\u0c41. \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c06\u0c17\u0c3f\u0c24\u0c47, \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk113 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk114 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c3f, \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c2e\u0c3e\u0c30\u0c15\u0c41\u0c02\u0c21\u0c3e \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2e\u0c4a\u0c26\u0c32\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f, \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk115 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c3e\u0c32\u0c3e?\n\nk116 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c3f, \u0c26\u0c3e\u0c28\u0c3f \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c32\u0c4b \u0c2e\u0c3e\u0c30\u0c15\u0c41\u0c02\u0c21\u0c3e \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c32\u0c4b \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41, \u0c08 \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c24\u0c3f\u0c30\u0c3f\u0c17\u0c3f \u0c30\u0c3e\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk117 = \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c02\u0c21\u0c3f\n\nk118 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c3f, \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c2e\u0c3e\u0c30\u0c15\u0c41\u0c02\u0c21\u0c3e \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c24\u0c3f\u0c30\u0c3f\u0c17\u0c3f \u0c30\u0c3e\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk119 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c3e\u0c32\u0c3e?\n\nk120 = \u0c08 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c02\u0c21\u0c3f\n\nk121 = \u0c08 PC \u0c32\u0c4b \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c43\u0c37\u0c4d\u0c1f\u0c3f\u0c26\u0c4d\u0c26\u0c3e\u0c02\n\nk122 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk123 = \u0c2e\u0c40 \u0c1c\u0c4d\u0c1e\u0c3e\u0c2a\u0c15\u0c3e\u0c32\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c3e\u0c2f\u0c3f. \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c32\u0c47\u0c15\u0c41\u0c02\u0c21\u0c3e\u0c28\u0c47 \u0c24\u0c46\u0c30\u0c41\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk124 = PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk125 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk126 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c06\u0c2b\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c02\u0c26\u0c3f.\n\nk127 = \u0c21\u0c3e\u0c37\u0c4d\u200c\u0c2c\u0c4b\u0c30\u0c4d\u0c21\u0c4d PIN \u0c15\u0c4d\u0c32\u0c3f\u0c2f\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c3e\u0c32\u0c3e?\n\nk128 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d, \u0c07\u0c02\u0c15\u0c3e \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = \u0c2e\u0c40\u00b7\u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk131 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d, \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk132 = \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d\u00b7\u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41\n\nk133 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk134 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2c\u0c3e\u0c17\u0c41\u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk135 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c3e\u0c32\u0c3e? \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c28\u0c4d\u0c28 \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c21\u0c3f\u0c38\u0c4d\u200c\u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk136 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk137 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c42\u0c38\u0c3f \u0c09\u0c02\u0c26\u0c3f\n\nk138 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c26\u0c41, \u0c2e\u0c40 \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c06\u0c28\u0c4d \u0c05\u0c2f\u0c3e\u0c15 \u0c2e\u0c30\u0c4b \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c15\u0c42\u0c21\u0c3e. \u0c2e\u0c40 \u0c38\u0c4a\u0c02\u0c24 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c2b\u0c4b\u0c28\u0c4d \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c30\u0c4b \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f, \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk139 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c26\u0c41, \u0c2e\u0c40 \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c06\u0c28\u0c4d \u0c05\u0c2f\u0c3e\u0c15 \u0c2e\u0c30\u0c4b \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c15\u0c42\u0c21\u0c3e. \u0c2e\u0c40 \u0c38\u0c4a\u0c02\u0c24 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c2b\u0c4b\u0c28\u0c4d \u0c32\u0c47\u0c26\u0c3e \u0c2e\u0c30\u0c4b \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f, \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f. \u0c05\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 windows, journal \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d \u0c35\u0c3e\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c3e \u0c05\u0c28\u0c3f \u0c05\u0c21\u0c17\u0c35\u0c1a\u0c4d\u0c1a\u0c41, \u0c38\u0c4d\u0c1f\u0c3e\u0c02\u0c21\u0c30\u0c4d\u0c21\u0c4d \u0c16\u0c3e\u0c24\u0c3e\u0c32\u0c4b \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c3e\u0c32\u0c3f.\n\nk140 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c2e\u0c3e\u0c30\u0c4d\u0c1a\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f.\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c41\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c3f.\n\nk143 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f\n\nk144 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk145 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. windows \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f \u0c05\u0c21\u0c17\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c28\u0c3e, \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c02\u0c15\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c47, windows \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c07\u0c02\u0c24\u0c15\u0c41 \u0c2e\u0c41\u0c02\u0c26\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d journal \u0c28\u0c41 \u0c05\u0c21\u0c4d\u0c21\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c42 \u0c09\u0c02\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c41. \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d Windows Security \u0c32\u0c4b Firewall & network protection \u203a Allow an app through firewall \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk146 = \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk147 = \u0c05\u0c26\u0c47 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c28\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c35\u0c41.\n\nk148 = \u0c05\u0c26\u0c47 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c28\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c35\u0c41. windows \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f \u0c05\u0c21\u0c17\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c28\u0c3e, \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c02\u0c15\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c47, windows \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c07\u0c02\u0c24\u0c15\u0c41 \u0c2e\u0c41\u0c02\u0c26\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d journal \u0c28\u0c41 \u0c05\u0c21\u0c4d\u0c21\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c42 \u0c09\u0c02\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c41. \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d Windows Security \u0c32\u0c4b Firewall & network protection \u203a Allow an app through firewall \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk149 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32 \u0c35\u0c3f\u0c2d\u0c3e\u0c17\u0c02\u0c32\u0c4b \u0c06 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c2b\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c47, \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2f\u0c3e\u0c15\u0c4d\u0c38\u0c46\u0c38\u0c4d \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk150 = \"\u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32\u0c41\" \u0c06\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c09\u0c28\u0c4d\u0c28\u0c02\u0c24\u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c24\u0c46\u0c30\u0c3f\u0c1a\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c0f\u0c1c\u0c46\u0c02\u0c1f\u0c4d\u200c\u0c32 \u0c35\u0c3f\u0c2d\u0c3e\u0c17\u0c02\u0c32\u0c4b \u0c06 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c2b\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c47, \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2f\u0c3e\u0c15\u0c4d\u0c38\u0c46\u0c38\u0c4d \u0c2e\u0c42\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. windows \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f \u0c05\u0c21\u0c17\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c28\u0c3e, \u0c12\u0c15 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c02\u0c15\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c24\u0c47, windows \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c07\u0c02\u0c24\u0c15\u0c41 \u0c2e\u0c41\u0c02\u0c26\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c38\u0c46\u0c1f\u0c4d\u0c1f\u0c3f\u0c02\u0c17\u0c4d journal \u0c28\u0c41 \u0c05\u0c21\u0c4d\u0c21\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c42 \u0c09\u0c02\u0c21\u0c35\u0c1a\u0c4d\u0c1a\u0c41. \u0c05\u0c21\u0c4d\u0c2e\u0c3f\u0c28\u0c3f\u0c38\u0c4d\u0c1f\u0c4d\u0c30\u0c47\u0c1f\u0c30\u0c4d Windows Security \u0c32\u0c4b Firewall & network protection \u203a Allow an app through firewall \u0c26\u0c4d\u0c35\u0c3e\u0c30\u0c3e \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk151 = \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c42 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk152 = \u0c0e\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c42 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41 \u00b7 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f { $date }\n\nk153 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk154 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c47\u0c1c\u0c40 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk155 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk156 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f\n\nk157 = \u0c12\u0c15 \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c2a\u0c48 \u0c12\u0c15\u0c38\u0c3e\u0c30\u0c3f \u0c12\u0c15 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f, \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c2e\u0c30\u0c4b \u0c16\u0c3e\u0c24\u0c3e \u0c24\u0c28\u0c26\u0c3f \u0c28\u0c21\u0c41\u0c2a\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f. \u0c06 \u0c16\u0c3e\u0c24\u0c3e \u0c24\u0c28 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c2a\u0c3e\u0c15, \u0c32\u0c47\u0c26\u0c3e \u0c32\u0c3e\u0c17\u0c4d \u0c06\u0c2b\u0c4d \u0c05\u0c2f\u0c3e\u0c15, \u0c2e\u0c40\u0c26\u0c3f \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c17\u0c32\u0c26\u0c41.\n\nk158 = \u0c08 \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d\u200c\u0c2a\u0c48 \u0c2e\u0c30\u0c4b \u0c16\u0c3e\u0c24\u0c3e \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk159 = \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c28\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk160 = \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f\n\nk161 = \"{ $label }\" \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c4d\u0c35\u0c17\u0c32\u0c26\u0c41\n\nk162 = \u0c15\u0c4a\u0c24\u0c4d\u0c24 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c17\u0c32\u0c26\u0c41\n\nk163 = \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c07\u0c26\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c15\u0c28\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c02\u0c21\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c3e?\n\nk164 = \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c07\u0c26\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c15\u0c28\u0c3f\u0c2a\u0c3f\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f. \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c05\u0c15\u0c4d\u0c15\u0c21\u0c47 \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c02\u0c21\u0c3f. \u0c05\u0c26\u0c3f \u0c0e\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c1a\u0c48\u0c28\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c17\u0c32\u0c26\u0c41. \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c3e?\n\nk165 = solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c05\u0c21\u0c3f\u0c17\u0c3f\u0c24\u0c47, \u0c07\u0c26\u0c47 \u0c2e\u0c3e\u0c30\u0c4d\u0c15\u0c4d \u0c15\u0c28\u0c2c\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c05\u0c15\u0c4d\u0c15\u0c21 \u0c38\u0c2e\u0c3e\u0c27\u0c3e\u0c28\u0c02 \u0c07\u0c35\u0c4d\u0c35\u0c02\u0c21\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c32\u0c47\u0c26\u0c3e?\n\nk166 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f, \u0c32\u0c47\u0c26\u0c3e \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41 \u0c15\u0c3f\u0c02\u0c26 \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk167 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c2c\u0c21\u0c3f\u0c02\u0c26\u0c3f. \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c4d \u0c05\u0c2f\u0c4d\u0c2f\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c06 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c24\u0c4b \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c4d\u0c35\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c26\u0c41.\n\nk168 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk169 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c42\u0c38\u0c3f \u0c09\u0c02\u0c26\u0c3f, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c2e\u0c30\u0c4b \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02 \u0c26\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c07\u0c02\u0c15\u0c3e \u0c28\u0c47\u0c30\u0c41\u0c17\u0c3e \u0c1a\u0c47\u0c30\u0c32\u0c47\u0c26\u0c41. \u0c2e\u0c40 \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c15\u0c41 \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f, \u0c32\u0c47\u0c26\u0c3e \u0c0e\u0c15\u0c4d\u0c15\u0c21\u0c3f \u0c28\u0c41\u0c02\u0c21\u0c48\u0c28\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f. \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c17\u0c32\u0c26\u0c41.\n\nk170 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c15\u0c4b\u0c21\u0c4d\n\nk171 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk172 = \u0c08 \u0c15\u0c4b\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c4d\u0c15\u0c3e\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c32\u0c47\u0c26\u0c3e \u0c1a\u0c47\u0c30\u0c4d\u0c1a\u0c3e\u0c32\u0c28\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\u0c32\u0c4b \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c24\u0c46\u0c30\u0c35\u0c02\u0c21\u0c3f.\n\nk173 = \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c24\u0c46\u0c30\u0c41\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk174 = \u0c08 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47. \u0c05\u0c26\u0c3f \u0c15\u0c3e\u0c2a\u0c40 \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f, \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2a\u0c47\u0c38\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk175 = \u0c08 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c32\u0c3f\u0c02\u0c15\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c15\u0c41 \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47. \u0c26\u0c40\u0c28\u0c4d\u0c28\u0c3f \u0c15\u0c3e\u0c2a\u0c40 \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f, \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f solstone \u0c2f\u0c3e\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c2a\u0c47\u0c38\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f.\n\nk176 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d\n\nk177 = \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41\n\nk178 = \u0c39\u0c4b\u0c2e\u0c4d\n\nk179 = \u0c32\u0c4a\u0c15\u0c47\u0c37\u0c28\u0c4d\n\nk180 = \u0c30\u0c28\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f\n\nk181 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c2a\u0c4d\n\nk182 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41\n\nk183 = \u0c2a\u0c40\u0c30\u0c4d \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c41\n\nk184 = journal \u0c15\u0c4d\u0c35\u0c3f\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk185 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c06\u0c17\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk186 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c32\u0c4b \u0c2a\u0c4d\u0c30\u0c48\u0c35\u0c47\u0c1f\u0c4d \u0c28\u0c46\u0c1f\u0c4d\u200c\u0c35\u0c30\u0c4d\u0c15\u0c4d\u200c\u0c28\u0c41 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f \u2192\n\nk187 = \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk188 = { $name } \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c15\u0c4d\u0c38\u0c46\u0c38\u0c4d \u0c15\u0c4b\u0c32\u0c4d\u0c2a\u0c4b\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c46\u0c2f\u0c3f\u0c30\u0c3f\u0c02\u0c17\u0c4d \u0c1a\u0c47\u0c2f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk189 = \u0c08 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk190 = { $name } \u0c24\u0c40\u0c38\u0c3f\u0c35\u0c47\u0c2f\u0c3e\u0c32\u0c3e?\n\nk191 = \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk192 = \u0c30\u0c28\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u2192\n\nk193 = solstone \u0c2f\u0c3e\u0c2a\u0c4d\n\nk194 = \u0c08 PC \u0c32\u0c4b \u0c28\u0c21\u0c41\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c2e\u0c40\u0c30\u0c41 \u0c06\u0c28\u0c4d \u0c1a\u0c47\u0c38\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c2e\u0c40 \u0c2e\u0c48\u0c15\u0c4d\u0c30\u0c4b\u0c2b\u0c4b\u0c28\u0c4d, \u0c38\u0c4d\u0c15\u0c4d\u0c30\u0c40\u0c28\u0c4d \u0c2e\u0c30\u0c3f\u0c2f\u0c41 \u0c15\u0c02\u0c2a\u0c4d\u0c2f\u0c42\u0c1f\u0c30\u0c4d \u0c27\u0c4d\u0c35\u0c28\u0c3f \u0c06\u0c2b\u0c4d\u200c\u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c3e\u0c2f\u0c3f.\n\nk195 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk196 = \u0c07\u0c26\u0c3f \u0c0f\u0c2e\u0c3f \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f\n\nk197 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\n\nk198 = \u0c08 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c3f \u0c2e\u0c30\u0c4b \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c09\u0c28\u0c4d\u0c28 \u0c1a\u0c4b\u0c1f\u0c41\u0c24\u0c4b \u0c05\u0c24\u0c3f\u0c35\u0c4d\u0c2f\u0c3e\u0c2a\u0c4d\u0c24\u0c3f \u0c1a\u0c46\u0c02\u0c26\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f. \u0c35\u0c47\u0c30\u0c47 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c28\u0c41 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c02\u0c21\u0c3f.\n\nk199 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c09\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c05\u0c02\u0c24\u0c3e \u0c08 \u0c2b\u0c4b\u0c32\u0c4d\u0c21\u0c30\u0c4d\u200c\u0c32\u0c4b, \u0c08 PC \u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk200 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f\n\nk201 = { $path } \u0c32\u0c4b\u0c28\u0c3f \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c35\u0c46\u0c28\u0c15\u0c4d\u0c15\u0c3f \u0c35\u0c46\u0c33\u0c4d\u0c33\u0c02\u0c21\u0c3f\n\nk202 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\n\nk203 = \u0c08 PC \u0c32\u0c4b \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f, \u0c26\u0c3e\u0c28\u0c3f\u0c32\u0c4b\u0c15\u0c3f \u0c35\u0c46\u0c33\u0c4d\u0c33\u0c47\u0c26\u0c3f \u0c05\u0c02\u0c24\u0c3e \u0c09\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk204 = \u0c2e\u0c4b\u0c21\u0c32\u0c4d\u200c\u0c15\u0c41 \u0c2a\u0c02\u0c2a\u0c47 \u0c05\u0c2d\u0c4d\u0c2f\u0c30\u0c4d\u0c25\u0c28\u0c32\u0c41 \u0c08 PC \u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c3e\u0c2f\u0c3f. \"\u0c15\u0c4a\u0c28\u0c38\u0c3e\u0c17\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\" \u0c28\u0c4a\u0c15\u0c4d\u0c15\u0c3f\u0c24\u0c47 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c2e\u0c4a\u0c26\u0c32\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = \u0c08 PC \u0c32\u0c4b\n\nk209 = \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c2a\u0c4d \u0c28\u0c41\u0c02\u0c21\u0c3f \u0c30\u0c40\u0c38\u0c4d\u0c1f\u0c4b\u0c30\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk210 = \u0c08 PC \u0c32\u0c4b \u0c2e\u0c40\u0c30\u0c41 \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c06\u0c1f\u0c4b\u0c2e\u0c47\u0c1f\u0c3f\u0c15\u0c4d\u200c\u0c17\u0c3e \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk211 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk212 = \u0c26\u0c36 { $n } / 8\n\nk213 = \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c15\u0c2e\u0c41\u0c02\u0c26\u0c47 \u0c06\u0c17\u0c3f\u0c02\u0c26\u0c3f.\n\nk214 = \u0c26\u0c40\u0c28\u0c3f\u0c15\u0c3f \u0c12\u0c15 \u0c28\u0c3f\u0c2e\u0c3f\u0c37\u0c02 \u0c2a\u0c1f\u0c4d\u0c1f\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk215 = \u0c2e\u0c40\u0c30\u0c41 \u0c0f\u0c26\u0c3f \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28\u0c3e \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c08 PC \u0c32\u0c4b\u0c28\u0c47 \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f. \u0c07\u0c26\u0c3f \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c1c\u0c30\u0c41\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47 \u0c28\u0c3f\u0c30\u0c4d\u0c23\u0c2f\u0c3f\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk216 = \u0c06\u0c32\u0c4b\u0c1a\u0c28\n\nk217 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c3e\u0c28\u0c41 \u0c09\u0c02\u0c1a\u0c41\u0c15\u0c41\u0c28\u0c4d\u0c28\u0c26\u0c3f \u0c05\u0c30\u0c4d\u0c25\u0c02 \u0c1a\u0c47\u0c38\u0c41\u0c15\u0c4b\u0c35\u0c21\u0c3e\u0c28\u0c3f\u0c15\u0c3f \u0c07\u0c26\u0c3f \u0c38\u0c39\u0c3e\u0c2f\u0c2a\u0c21\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c1c\u0c30\u0c17\u0c3e\u0c32\u0c4b \u0c38\u0c46\u0c1f\u0c2a\u0c4d\u200c\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c3e \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24 \u0c0e\u0c02\u0c1a\u0c41\u0c15\u0c4b\u0c35\u0c1a\u0c4d\u0c1a\u0c41.\n\nk218 = \u0c06\u0c32\u0c4b\u0c1a\u0c28 \u0c0e\u0c15\u0c4d\u0c15\u0c21 \u0c1c\u0c30\u0c41\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f?\n\nk219 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk220 = File Explorer \u0c32\u0c4b \u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f\n\nk221 = \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk228 = \u0c2e\u0c40\u0c30\u0c41 \u0c32\u0c3e\u0c17\u0c3f\u0c28\u0c4d \u0c05\u0c2f\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk229 = \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c2a\u0c4d\n\nk230 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c25\u0c3f\u0c24\u0c3f \u0c1a\u0c26\u0c35\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f\n\nk231 = \u0c2e\u0c4b\u0c21\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c46\u0c1f\u0c2a\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk232 = \u0c08 PC\u200c\u0c28\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk233 = \u0c2e\u0c4b\u0c21\u0c32\u0c4d\u200c\u0c32\u0c41 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c41\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c3f\n\nk234 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d\u200c\u0c28\u0c41 \u0c38\u0c3f\u0c26\u0c4d\u0c27\u0c02 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk235 = \u0c2e\u0c40 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk236 = \u0c06\u0c2a\u0c02\u0c21\u0c3f\n\nk237 = journal\n\nk238 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c2a\u0c4d\u0c30\u0c2f\u0c24\u0c4d\u0c28\u0c3f\u0c02\u0c1a\u0c02\u0c21\u0c3f\n\nk239 = \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41\n\nk240 = \u0c2a\u0c47\u0c30\u0c41 \u0c32\u0c47\u0c28\u0c3f \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c02\n\nk241 = couldn't complete that update action. try again.\n\nk242 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c15\u0c4b\u0c38\u0c02 \u0c38\u0c4d\u0c35\u0c2f\u0c02\u0c1a\u0c3e\u0c32\u0c15\u0c02\u0c17\u0c3e \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f\n\nk243 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c28\u0c41 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk244 = \u0c38\u0c4d\u0c35\u0c2f\u0c02\u0c1a\u0c3e\u0c32\u0c15 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41\n\nk245 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d\u200c\u0c32\u0c4b \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c38\u0c41\u0c15\u0c41\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk246 = \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $target } \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c09\u0c02\u0c26\u0c3f\n\nk247 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f\n\nk248 = \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f\n\nk249 = \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk250 = \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c15\u0c4a\u0c24\u0c4d\u0c24\u0c26\u0c3f \u0c15\u0c4b\u0c38\u0c02 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f\u2026\n\nk251 = \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c30\u0c4b\u0c1c\u0c41\n\nk252 = \u0c07\u0c26\u0c3f \u0c21\u0c47\u0c1f\u0c3e \u0c35\u0c3f\u0c28\u0c3f\u0c2f\u0c4b\u0c17\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c32\u0c46\u0c15\u0c4d\u0c15\u0c3f\u0c02\u0c1a\u0c47 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d. \u0c05\u0c02\u0c26\u0c41\u0c15\u0c47 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk253 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c02\u0c1a\u0c26\u0c41, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c05\u0c26\u0c3f \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk254 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c30\u0c4b\u0c2e\u0c3f\u0c02\u0c17\u0c4d, \u0c15\u0c3e\u0c2c\u0c1f\u0c4d\u0c1f\u0c3f \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk255 = \u0c08 \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d\u200c\u0c28\u0c41 \u0c05\u0c28\u0c41\u0c2e\u0c24\u0c3f\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c24\u0c46\u0c32\u0c3f\u0c2f\u0c26\u0c41. \u0c05\u0c02\u0c26\u0c41\u0c15\u0c47 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c47\u0c1a\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk256 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk257 = \u0c15\u0c4a\u0c24\u0c4d\u0c24\u0c26\u0c3f \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c2f\u0c4d\u0c2f\u0c47 \u0c35\u0c30\u0c15\u0c41 \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c1f\u0c41\u0c02\u0c26\u0c3f.\n\nk258 = { $target } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk259 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c09\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c21\u0c02 \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41.\n\nk260 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c09\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c21\u0c02 \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c38\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c07\u0c15\u0c4d\u0c15\u0c21\u0c47 \u0c09\u0c02\u0c26\u0c3f.\n\nk261 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk262 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41.\n\nk263 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41. \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c07\u0c02\u0c15\u0c3e \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f \u0c09\u0c02\u0c26\u0c3f.\n\nk264 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c35\u0c3f\u0c2b\u0c32\u0c2e\u0c48\u0c02\u0c26\u0c3f\n\nk265 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c26\u0c3f. \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24\u0c3f \u0c38\u0c3e\u0c30\u0c3f \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk266 = \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c15 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c26\u0c41. \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c15\u0c4b\u0c38\u0c02 \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f.\n\nk267 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c2a\u0c42\u0c30\u0c4d\u0c24\u0c3f \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk268 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c15\u0c2a\u0c4b\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c28 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c07\u0c02\u0c15\u0c3e \u0c07\u0c15\u0c4d\u0c15\u0c21 \u0c09\u0c02\u0c26\u0c3f.\n\nk269 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c15\u0c3e\u0c32\u0c47\u0c26\u0c41\n\nk270 = journal { $version }\n\nk271 = \u0c0e\u0c02\u0c24 \u0c24\u0c30\u0c1a\u0c41\u0c17\u0c3e\n\nk272 = \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk273 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c28\u0c41 \u0c05\u0c2e\u0c32\u0c41 \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c4b\u0c02\u0c26\u0c3f.\n\nk274 = { $downloaded } \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c05\u0c35\u0c41\u0c24\u0c4b\u0c02\u0c26\u0c3f\n\nk275 = \u0c07\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c47\n\nk276 = \u0c1a\u0c3f\u0c35\u0c30\u0c3f\u0c38\u0c3e\u0c30\u0c3f \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c38\u0c3f\u0c02\u0c26\u0c3f { $relative }\n\nk277 = \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c28\u0c46\u0c32\n\nk278 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c15\u0c4b\u0c38\u0c02 \u0c07\u0c2a\u0c4d\u0c2a\u0c1f\u0c3f\u0c35\u0c30\u0c15\u0c41 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c32\u0c47\u0c26\u0c41\n\nk279 = \u0c35\u0c3f\u0c28\u0c3f\u0c2f\u0c4b\u0c17 \u0c21\u0c47\u0c1f\u0c3e \u0c0f\u0c26\u0c40 \u0c2a\u0c02\u0c2a\u0c2c\u0c21\u0c26\u0c41. \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32 \u0c15\u0c4b\u0c38\u0c02 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c38\u0c4d\u0c24\u0c47 \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d\u200c\u0c32 \u0c1c\u0c3e\u0c2c\u0c3f\u0c24\u0c3e \u0c35\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f. \u0c2a\u0c30\u0c3f\u0c2e\u0c3f\u0c24\u0c41\u0c32\u0c41 \u0c32\u0c47\u0c28\u0c3f \u0c15\u0c28\u0c46\u0c15\u0c4d\u0c37\u0c28\u0c4d\u200c\u0c32\u0c4b \u0c2e\u0c3e\u0c24\u0c4d\u0c30\u0c2e\u0c47 \u0c2c\u0c4d\u0c2f\u0c3e\u0c15\u0c4d\u200c\u0c17\u0c4d\u0c30\u0c4c\u0c02\u0c21\u0c4d \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1c\u0c30\u0c41\u0c17\u0c41\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk280 = \u0c35\u0c46\u0c30\u0c4d\u0c37\u0c28\u0c4d { $downloaded } \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c05\u0c2f\u0c3f\u0c02\u0c26\u0c3f. \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c2f\u0c3e\u0c2a\u0c4d \u0c24\u0c30\u0c4d\u0c35\u0c3e\u0c24\u0c3f \u0c38\u0c3e\u0c30\u0c3f \u0c38\u0c4d\u0c1f\u0c3e\u0c30\u0c4d\u0c1f\u0c4d \u0c05\u0c2f\u0c3f\u0c28\u0c2a\u0c4d\u0c2a\u0c41\u0c21\u0c41 \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c26\u0c3e\u0c28\u0c4d\u0c28\u0c3f \u0c07\u0c28\u0c4d\u200c\u0c38\u0c4d\u0c1f\u0c3e\u0c32\u0c4d \u0c1a\u0c47\u0c38\u0c4d\u0c24\u0c41\u0c02\u0c26\u0c3f.\n\nk281 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c02\u0c21\u0c3f\n\nk282 = \u0c2e\u0c33\u0c4d\u0c33\u0c40 \u0c21\u0c4c\u0c28\u0c4d\u200c\u0c32\u0c4b\u0c21\u0c4d \u0c1a\u0c47\u0c2f\u0c02\u0c21\u0c3f\n\nk283 = \u0c08 \u0c2c\u0c3f\u0c32\u0c4d\u0c21\u0c4d \u0c24\u0c28\u0c02\u0c24\u0c1f \u0c24\u0c3e\u0c28\u0c47 \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c09\u0c28\u0c4d\u0c28\u0c3e\u0c2f\u0c4b \u0c32\u0c47\u0c26\u0c4b \u0c38\u0c30\u0c3f\u0c1a\u0c42\u0c21\u0c21\u0c02 \u0c38\u0c3e\u0c27\u0c4d\u0c2f\u0c02 \u0c15\u0c3e\u0c26\u0c41.\n\nk284 = \u0c05\u0c2a\u0c4d\u200c\u0c21\u0c47\u0c1f\u0c4d\u200c\u0c32\u0c41 \u0c05\u0c02\u0c26\u0c41\u0c2c\u0c3e\u0c1f\u0c41\u0c32\u0c4b \u0c32\u0c47\u0c35\u0c41\n\nk285 = \u0c1c\u0c30\u0c4d\u0c28\u0c32\u0c4d \u0c24\u0c3e\u0c1c\u0c3e\u0c17\u0c3e \u0c09\u0c02\u0c26\u0c3f\n\nk286 = \u0c2a\u0c4d\u0c30\u0c24\u0c3f \u0c35\u0c3e\u0c30\u0c02\n\nk287 = \u0c0f\u0c2e\u0c3f \u0c1c\u0c30\u0c3f\u0c17\u0c3f\u0c02\u0c26\u0c3f\n\nk288 = \u0c2e\u0c40 \u0c2a\u0c30\u0c3f\u0c15\u0c30\u0c3e\u0c32\u0c41\n\n",
"th": "k0 = \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk1 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e17\u0e2d\u0e23\u0e4c\u0e21\u0e34\u0e19\u0e31\u0e25\n\nk2 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e22\u0e49\u0e32\u0e22\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e2d\u0e22\u0e39\u0e48\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\u0e15\u0e31\u0e49\u0e07\u0e41\u0e15\u0e48\u0e41\u0e23\u0e01\n\nk3 = \u0e01\u0e32\u0e23\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e0a\u0e48\u0e27\u0e22\u0e1b\u0e01\u0e1b\u0e49\u0e2d\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e14\u0e49\u0e08\u0e32\u0e01 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk4 = \u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk5 = solstone\n\nk6 = \u0e40\u0e1a\u0e23\u0e32\u0e27\u0e4c\u0e40\u0e0b\u0e2d\u0e23\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e40\u0e1b\u0e34\u0e14\n\nk7 = \u0e2b\u0e19\u0e49\u0e32\u0e15\u0e48\u0e32\u0e07\u0e19\u0e35\u0e49\u0e08\u0e30\u0e44\u0e1b\u0e15\u0e48\u0e2d\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk8 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e43\u0e19\u0e40\u0e1a\u0e23\u0e32\u0e27\u0e4c\u0e40\u0e0b\u0e2d\u0e23\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk9 = \u0e22\u0e01\u0e40\u0e25\u0e34\u0e01\n\nk10 = \u0e40\u0e25\u0e37\u0e2d\u0e01\n\nk11 = \u0e1b\u0e34\u0e14\n\nk12 = \u0e19\u0e35\u0e48\u0e04\u0e37\u0e2d journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk13 = \u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e15\u0e48\u0e2d\n\nk14 = \u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e15\u0e48\u0e2d\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone\n\nk15 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e41\u0e25\u0e49\u0e27 \u2713\n\nk16 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e41\u0e25\u0e49\u0e27\n\nk17 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\n\nk18 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e40\u0e25\u0e37\u0e2d\u0e01\u0e02\u0e49\u0e2d\u0e04\u0e27\u0e32\u0e21\u0e41\u0e25\u0e49\u0e27\u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\n\nk19 = \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk20 = \u0e08\u0e30\u0e2b\u0e21\u0e14\u0e2d\u0e32\u0e22\u0e38\u0e43\u0e19 { $time }\n\nk21 = \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk22 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e21\u0e35\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk23 = \u0e42\u0e2b\u0e25\u0e14\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk24 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e42\u0e2b\u0e25\u0e14\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u2026\n\nk25 = \u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk26 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk27 = journal \u0e2d\u0e37\u0e48\u0e19\n\nk28 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk29 = \u0e1e\u0e37\u0e49\u0e19\u0e17\u0e35\u0e48\u0e14\u0e34\u0e2a\u0e01\u0e4c\u0e17\u0e35\u0e48\u0e43\u0e0a\u0e49\n\nk30 = \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk31 = \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk32 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk33 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e23\u0e34\u0e48\u0e21\u2026\n\nk34 = \u0e2b\u0e22\u0e38\u0e14\u0e41\u0e25\u0e49\u0e27\n\nk35 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e2b\u0e22\u0e38\u0e14\u2026\n\nk36 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e41\u0e2d\u0e1b solstone \u0e2a\u0e33\u0e2b\u0e23\u0e31\u0e1a windows\n\nk37 = { $done } \u0e08\u0e32\u0e01 { $total }\n\nk38 = task_installed \u0e15\u0e49\u0e2d\u0e07\u0e40\u0e1b\u0e47\u0e19\u0e04\u0e48\u0e32\u0e1a\u0e39\u0e25\u0e35\u0e19\n\nk39 = journal \u0e44\u0e21\u0e48\u0e23\u0e30\u0e1a\u0e38\u0e2a\u0e32\u0e40\u0e2b\u0e15\u0e38\n\nk40 = \u0e40\u0e23\u0e35\u0e22\u0e01\u0e43\u0e0a\u0e49 { \"solstone journal\" } \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49: { $error }\n\nk41 = \u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e15\u0e23\u0e07\u0e01\u0e31\u0e1a\u0e17\u0e35\u0e48\u0e41\u0e2a\u0e14\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk42 = \u0e44\u0e21\u0e48\u0e23\u0e39\u0e49\u0e08\u0e31\u0e01\u0e08\u0e38\u0e14\u0e1b\u0e23\u0e30\u0e2a\u0e07\u0e04\u0e4c\u0e02\u0e2d\u0e07\u0e25\u0e33\u0e14\u0e31\u0e1a\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19 { $intent }\n\nk43 = \u0e44\u0e21\u0e48\u0e1e\u0e1a\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e31\u0e49\u0e19\n\nk44 = \u0e40\u0e25\u0e37\u0e2d\u0e01\u0e17\u0e35\u0e48\u0e40\u0e01\u0e47\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk45 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e41\u0e25\u0e49\u0e27 \u0e40\u0e1b\u0e34\u0e14\u0e41\u0e2d\u0e1b\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e17\u0e33\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk46 = \u0e02\u0e49\u0e32\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e2d\u0e1b\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01\u0e41\u0e2d\u0e1b journal \u0e41\u0e25\u0e49\u0e27\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk47 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e15\u0e48\u0e2d\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk48 = \u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19\u0e23\u0e39\u0e1b\u0e41\u0e1a\u0e1a\u0e44\u0e1a\u0e15\u0e4c\n\nk49 = \u0e21\u0e35\u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e21\u0e32\u0e01\u0e40\u0e01\u0e34\u0e19\u0e44\u0e1b\n\nk50 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\n\nk51 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\n\nk52 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e02\u0e19\u0e32\u0e14\u0e44\u0e2d\u0e04\u0e2d\u0e19\n\nk53 = \u0e20\u0e32\u0e1e\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e02\u0e19\u0e32\u0e14 { $side } px \u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48 PNG \u0e02\u0e19\u0e32\u0e14 { $side } px\n\nk54 = \u0e02\u0e19\u0e32\u0e14\u0e44\u0e2d\u0e04\u0e2d\u0e19\u0e1c\u0e34\u0e14\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14: { $side }\n\nk55 = \u0e19\u0e31\u0e48\u0e19\u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e17\u0e35\u0e48\u0e2d\u0e22\u0e39\u0e48\u0e02\u0e2d\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk56 = journal \u0e44\u0e21\u0e48\u0e15\u0e2d\u0e1a\u0e2a\u0e19\u0e2d\u0e07\n\nk57 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e15\u0e2d\u0e1a\u0e01\u0e25\u0e31\u0e1a\u0e14\u0e49\u0e27\u0e22\u0e2a\u0e16\u0e32\u0e19\u0e30 { $status }\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = \u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e15\u0e23\u0e07\u0e01\u0e31\u0e1a\u0e17\u0e35\u0e48\u0e41\u0e2a\u0e14\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk60 = \u0e21\u0e35\u0e01\u0e32\u0e23\u0e17\u0e33\u0e07\u0e32\u0e19\u0e2d\u0e37\u0e48\u0e19\u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e2d\u0e22\u0e39\u0e48 \u0e23\u0e2d\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e01\u0e48\u0e2d\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk61 = \u0e41\u0e2d\u0e1b\u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e31\u0e49\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk62 = \u0e19\u0e31\u0e48\u0e19\u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk63 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e1e\u0e32\u0e23\u0e32\u0e21\u0e34\u0e40\u0e15\u0e2d\u0e23\u0e4c on\n\nk64 = \u0e1a\u0e31\u0e19\u0e17\u0e36\u0e01\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e1f\u0e25\u0e4c\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e02\u0e2d\u0e07\u0e41\u0e2d\u0e1b\u0e41\u0e25\u0e49\u0e27\u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk65 = \u0e1b\u0e25\u0e32\u0e22\u0e17\u0e32\u0e07\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e40\u0e2a\u0e49\u0e19\u0e17\u0e32\u0e07\u0e1c\u0e34\u0e14\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14\n\nk66 = \u0e44\u0e21\u0e48\u0e23\u0e39\u0e49\u0e08\u0e31\u0e01\u0e04\u0e33\u0e02\u0e2d { $command }\n\nk67 = { $method } { $path } \u0e44\u0e21\u0e48\u0e43\u0e0a\u0e48\u0e40\u0e2a\u0e49\u0e19\u0e17\u0e32\u0e07\u0e02\u0e2d\u0e07 journal \u0e17\u0e35\u0e48\u0e41\u0e2d\u0e1b\u0e43\u0e0a\u0e49\n\nk68 = \u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e21\u0e35 Microsoft Edge WebView2 Runtime \u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07 WebView2 Runtime \u0e08\u0e32\u0e01 Microsoft \u0e41\u0e25\u0e49\u0e27\u0e40\u0e1b\u0e34\u0e14 journal \u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk69 = \u0e1a\u0e34\u0e25\u0e14\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e04\u0e33\u0e2a\u0e31\u0e48\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e1a\u0e1a\u0e40\u0e19\u0e17\u0e35\u0e1f\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk70 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e01\u0e48\u0e2d\u0e19\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19 journal\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = JSON \u0e02\u0e49\u0e2d\u0e04\u0e27\u0e32\u0e21\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e16\u0e39\u0e01\u0e15\u0e49\u0e2d\u0e07: { $error }\n\nk73 = \u0e1a\u0e34\u0e25\u0e14\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e04\u0e23\u0e31\u0e49\u0e07\u0e41\u0e23\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk74 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49: { $error }\n\nk75 = \u0e2d\u0e48\u0e32\u0e19\u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e02\u0e2d\u0e07 journal \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk76 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk77 = \u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08: { $error }\n\nk78 = windows \u0e40\u0e1b\u0e34\u0e14 { $target } \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk79 = couldn't open that folder.\n\nk80 = \u0e40\u0e1b\u0e34\u0e14\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 (\u0e02\u0e49\u0e2d\u0e1c\u0e34\u0e14\u0e1e\u0e25\u0e32\u0e14 windows { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = \u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 (\u0e02\u0e49\u0e2d\u0e1c\u0e34\u0e14\u0e1e\u0e25\u0e32\u0e14 windows { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = journal \u0e44\u0e21\u0e48\u0e23\u0e32\u0e22\u0e07\u0e32\u0e19\u0e2a\u0e16\u0e32\u0e19\u0e30\n\nk85 = \u0e2a\u0e04\u0e35\u0e21\u0e32\u0e2a\u0e16\u0e32\u0e19\u0e30\u0e1c\u0e34\u0e14\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e04\u0e32\u0e14: { $schema }\n\nk86 = \u0e1a\u0e31\u0e19\u0e17\u0e36\u0e01\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk87 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e17\u0e2d\u0e23\u0e4c\u0e21\u0e34\u0e19\u0e31\u0e25\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49: { $error }\n\nk88 = \u0e44\u0e21\u0e48\u0e23\u0e39\u0e49\u0e08\u0e31\u0e01\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\n\nk89 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk90 = \u0e41\u0e2d\u0e1b journal \u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e15\u0e48\u0e32\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = \u0e2a\u0e16\u0e32\u0e19\u0e30\n\nk93 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk94 = \u0e41\u0e2d\u0e1b\u0e19\u0e35\u0e49\u0e0a\u0e48\u0e27\u0e22\u0e43\u0e2b\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e17\u0e33\u0e07\u0e32\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e23\u0e32\u0e27\u0e4c\u0e40\u0e0b\u0e2d\u0e23\u0e4c\n\nk95 = \u0e20\u0e32\u0e1e\u0e23\u0e27\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk96 = \u0e1e\u0e1a journal \u0e41\u0e25\u0e49\u0e27\n\nk97 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d { $relative }\n\nk98 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48\n\nk99 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48 \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk100 = \u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d { $relative } \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk101 = \u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\u0e40\u0e27\u0e25\u0e32\u0e17\u0e35\u0e48\u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\n\nk102 = \u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\u0e40\u0e27\u0e25\u0e32\u0e17\u0e35\u0e48\u0e1e\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14 \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk103 = \u0e40\u0e1b\u0e34\u0e14\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk104 = \u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2b\u0e21\u0e14\u0e2d\u0e32\u0e22\u0e38\u0e41\u0e25\u0e49\u0e27\n\nk105 = \u0e15\u0e33\u0e41\u0e2b\u0e19\u0e48\u0e07\u0e17\u0e35\u0e48\u0e08\u0e31\u0e14\u0e40\u0e01\u0e47\u0e1a\n\nk106 = \u0e2b\u0e32\u0e01\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19 journal \u0e43\u0e2b\u0e49\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e43\u0e2b\u0e49\u0e40\u0e2a\u0e23\u0e47\u0e08\u0e2b\u0e23\u0e37\u0e2d\u0e02\u0e49\u0e32\u0e21\u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e19\u0e31\u0e49\u0e19 \u0e04\u0e38\u0e13\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e41\u0e2d\u0e1b\u0e20\u0e32\u0e22\u0e2b\u0e25\u0e31\u0e07\u0e44\u0e14\u0e49\u0e43\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk107 = \u0e02\u0e49\u0e32\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e41\u0e2d\u0e1b\n\nk108 = \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e25\u0e07\n\nk109 = \u0e2b\u0e32\u0e01\u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e2d\u0e07 journal \u0e19\u0e35\u0e49\u0e43\u0e19\u0e17\u0e35\u0e48\u0e19\u0e31\u0e49\u0e19 journal \u0e43\u0e2b\u0e21\u0e48\u0e08\u0e30\u0e23\u0e31\u0e1a\u0e0a\u0e48\u0e27\u0e07\u0e15\u0e48\u0e2d \u0e41\u0e25\u0e30 journal \u0e19\u0e35\u0e49\u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e0a\u0e49\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk110 = journal \u0e2d\u0e37\u0e48\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk111 = \u0e17\u0e31\u0e49\u0e07\u0e2a\u0e2d\u0e07\u0e21\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e36\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e17\u0e35\u0e48\u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\u0e2d\u0e22\u0e39\u0e48\n\nk112 = journal \u0e43\u0e19 { $path } \u0e43\u0e0a\u0e49\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e17\u0e35\u0e48\u0e40\u0e02\u0e49\u0e32\u0e23\u0e2b\u0e31\u0e2a\u0e0a\u0e38\u0e14\u0e19\u0e35\u0e49\u0e23\u0e48\u0e27\u0e21\u0e01\u0e31\u0e19 \u0e0b\u0e36\u0e48\u0e07\u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e42\u0e14\u0e22 sol pbc \u0e43\u0e0a\u0e49\u0e44\u0e14\u0e49\u0e17\u0e35\u0e25\u0e30 journal \u0e40\u0e17\u0e48\u0e32\u0e19\u0e31\u0e49\u0e19 \u0e2b\u0e32\u0e01 journal \u0e19\u0e35\u0e49\u0e2b\u0e22\u0e38\u0e14\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25 \u0e43\u0e2b\u0e49\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e0a\u0e49\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\u0e43\u0e19\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk113 = \u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e43\u0e2b\u0e21\u0e48\n\nk114 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e19 { $path } \u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e17\u0e33\u0e07\u0e32\u0e19\u0e41\u0e25\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e17\u0e35\u0e48\u0e40\u0e14\u0e34\u0e21\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e41\u0e1b\u0e25\u0e07 \u0e08\u0e32\u0e01\u0e19\u0e31\u0e49\u0e19\u0e08\u0e30\u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32 \u0e0b\u0e36\u0e48\u0e07\u0e04\u0e38\u0e13\u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e08\u0e32\u0e01\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e44\u0e14\u0e49\n\nk115 = \u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e43\u0e2b\u0e21\u0e48\u0e44\u0e2b\u0e21?\n\nk116 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e17\u0e33\u0e07\u0e32\u0e19\u0e41\u0e25\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e40\u0e14\u0e34\u0e21\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e41\u0e1b\u0e25\u0e07 \u0e23\u0e30\u0e2b\u0e27\u0e48\u0e32\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e04\u0e38\u0e13\u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e08\u0e32\u0e01\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\u0e44\u0e14\u0e49 \u0e41\u0e25\u0e30\u0e01\u0e25\u0e31\u0e1a\u0e21\u0e32\u0e43\u0e0a\u0e49 journal \u0e19\u0e35\u0e49\u0e44\u0e14\u0e49\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\n\nk117 = \u0e2a\u0e25\u0e31\u0e1a\n\nk118 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e19 { $path } \u0e08\u0e30\u0e2b\u0e22\u0e38\u0e14\u0e17\u0e33\u0e07\u0e32\u0e19\u0e41\u0e25\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e17\u0e35\u0e48\u0e40\u0e14\u0e34\u0e21\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e41\u0e1b\u0e25\u0e07 \u0e04\u0e38\u0e13\u0e01\u0e25\u0e31\u0e1a\u0e21\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e14\u0e49\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\n\nk119 = \u0e2a\u0e25\u0e31\u0e1a\u0e44\u0e1b\u0e22\u0e31\u0e07 journal \u0e43\u0e19 { $path } \u0e44\u0e2b\u0e21?\n\nk120 = \u0e2a\u0e25\u0e31\u0e1a\u0e44\u0e1b\u0e22\u0e31\u0e07 journal \u0e19\u0e35\u0e49\n\nk121 = \u0e21\u0e32\u0e2a\u0e23\u0e49\u0e32\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk122 = \u0e25\u0e49\u0e32\u0e07 PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\n\nk123 = \u0e04\u0e27\u0e32\u0e21\u0e17\u0e23\u0e07\u0e08\u0e33\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e42\u0e14\u0e22\u0e44\u0e21\u0e48\u0e43\u0e0a\u0e49 PIN \u0e1a\u0e19\u0e17\u0e38\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk124 = \u0e25\u0e49\u0e32\u0e07 PIN\n\nk125 = \u0e25\u0e49\u0e32\u0e07 PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk126 = PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e1b\u0e34\u0e14\u0e2d\u0e22\u0e39\u0e48\n\nk127 = \u0e25\u0e49\u0e32\u0e07 PIN \u0e41\u0e14\u0e0a\u0e1a\u0e2d\u0e23\u0e4c\u0e14\u0e44\u0e2b\u0e21?\n\nk128 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = journal\u00b7\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk131 = \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e02\u0e2d\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk132 = \u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u00b7\u0e43\u0e0a\u0e49\u0e07\u0e32\u0e19\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk133 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u2026\n\nk134 = \u0e0b\u0e48\u0e2d\u0e21\u0e41\u0e0b\u0e21\u0e2b\u0e23\u0e37\u0e2d\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e41\u0e2d\u0e1b journal \u0e43\u0e2b\u0e21\u0e48 \u0e41\u0e25\u0e49\u0e27\u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e43\u0e2b\u0e21\u0e48\n\nk135 = \u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e44\u0e2b\u0e21? \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e17\u0e35\u0e48\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e1c\u0e48\u0e32\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e2d\u0e22\u0e39\u0e48\u0e08\u0e30\u0e16\u0e39\u0e01\u0e15\u0e31\u0e14\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\n\nk136 = \u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk137 = \u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e41\u0e25\u0e49\u0e27\n\nk138 = \u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\u0e44\u0e14\u0e49 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e2d\u0e37\u0e48\u0e19\u0e08\u0e30\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e2b\u0e32\u0e01\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e42\u0e17\u0e23\u0e28\u0e31\u0e1e\u0e17\u0e4c\u0e2b\u0e23\u0e37\u0e2d\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2d\u0e37\u0e48\u0e19\u0e1c\u0e48\u0e32\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e2d\u0e07 \u0e43\u0e2b\u0e49\u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e08\u0e32\u0e01\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\n\nk139 = \u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e19\u0e35\u0e48\u0e44\u0e14\u0e49 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e2d\u0e37\u0e48\u0e19\u0e08\u0e30\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u0e2b\u0e32\u0e01\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e42\u0e17\u0e23\u0e28\u0e31\u0e1e\u0e17\u0e4c\u0e2b\u0e23\u0e37\u0e2d\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2d\u0e37\u0e48\u0e19\u0e1c\u0e48\u0e32\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e2d\u0e07 \u0e43\u0e2b\u0e49\u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e08\u0e32\u0e01\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22 \u0e08\u0e32\u0e01\u0e19\u0e31\u0e49\u0e19 windows \u0e2d\u0e32\u0e08\u0e16\u0e32\u0e21\u0e27\u0e48\u0e32\u0e08\u0e30\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e43\u0e2b\u0e49 journal \u0e43\u0e0a\u0e49\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e44\u0e2b\u0e21 \u0e2b\u0e32\u0e01\u0e43\u0e0a\u0e49\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e21\u0e32\u0e15\u0e23\u0e10\u0e32\u0e19 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e15\u0e49\u0e2d\u0e07\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\n\nk140 = \u0e40\u0e1b\u0e25\u0e35\u0e48\u0e22\u0e19\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk143 = \u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\n\nk144 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e02\u0e13\u0e30\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e2d\u0e22\u0e39\u0e48\n\nk145 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e02\u0e13\u0e30\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e2b\u0e32\u0e01 windows \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e16\u0e32\u0e21\u0e41\u0e25\u0e30\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e48\u0e2d\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e35\u0e49\u0e43\u0e19 windows \u0e2d\u0e32\u0e08\u0e1a\u0e25\u0e47\u0e2d\u0e01 journal \u0e2d\u0e22\u0e39\u0e48 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e44\u0e14\u0e49\u0e43\u0e19 \"\u0e04\u0e27\u0e32\u0e21\u0e1b\u0e25\u0e2d\u0e14\u0e20\u0e31\u0e22\u0e02\u0e2d\u0e07 Windows\" \u0e17\u0e35\u0e48 \"\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c & \u0e01\u0e32\u0e23\u0e1b\u0e49\u0e2d\u0e07\u0e01\u0e31\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\" \u203a \"\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e41\u0e2d\u0e1b\u0e1c\u0e48\u0e32\u0e19\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c\"\n\nk146 = \u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\n\nk147 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e42\u0e14\u0e22\u0e15\u0e23\u0e07\n\nk148 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e42\u0e14\u0e22\u0e15\u0e23\u0e07 \u0e2b\u0e32\u0e01 windows \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e16\u0e32\u0e21\u0e41\u0e25\u0e30\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e48\u0e2d\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e35\u0e49\u0e43\u0e19 windows \u0e2d\u0e32\u0e08\u0e1a\u0e25\u0e47\u0e2d\u0e01 journal \u0e2d\u0e22\u0e39\u0e48 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e44\u0e14\u0e49\u0e43\u0e19 \"\u0e04\u0e27\u0e32\u0e21\u0e1b\u0e25\u0e2d\u0e14\u0e20\u0e31\u0e22\u0e02\u0e2d\u0e07 Windows\" \u0e17\u0e35\u0e48 \"\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c & \u0e01\u0e32\u0e23\u0e1b\u0e49\u0e2d\u0e07\u0e01\u0e31\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\" \u203a \"\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e41\u0e2d\u0e1b\u0e1c\u0e48\u0e32\u0e19\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c\"\n\nk149 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e15\u0e23\u0e32\u0e1a\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e30\u0e1b\u0e34\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e1b\u0e34\u0e14\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e19\u0e35\u0e49\u0e43\u0e19\u0e2b\u0e19\u0e49\u0e32 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\" \u0e02\u0e2d\u0e07 journal\n\nk150 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e22\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e44\u0e14\u0e49\u0e15\u0e23\u0e32\u0e1a\u0e17\u0e35\u0e48\u0e40\u0e1b\u0e34\u0e14 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\u0e1a\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\" \u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e30\u0e1b\u0e34\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e1b\u0e34\u0e14\u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e19\u0e35\u0e49\u0e43\u0e19\u0e2b\u0e19\u0e49\u0e32 \"\u0e40\u0e2d\u0e40\u0e08\u0e19\u0e15\u0e4c\" \u0e02\u0e2d\u0e07 journal \u0e2b\u0e32\u0e01 windows \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e16\u0e32\u0e21\u0e41\u0e25\u0e30\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e01\u0e48\u0e2d\u0e19\u0e2b\u0e19\u0e49\u0e32\u0e19\u0e35\u0e49\u0e43\u0e19 windows \u0e2d\u0e32\u0e08\u0e1a\u0e25\u0e47\u0e2d\u0e01 journal \u0e2d\u0e22\u0e39\u0e48 \u0e1c\u0e39\u0e49\u0e14\u0e39\u0e41\u0e25\u0e23\u0e30\u0e1a\u0e1a\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e44\u0e14\u0e49\u0e43\u0e19 \"\u0e04\u0e27\u0e32\u0e21\u0e1b\u0e25\u0e2d\u0e14\u0e20\u0e31\u0e22\u0e02\u0e2d\u0e07 Windows\" \u0e17\u0e35\u0e48 \"\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c & \u0e01\u0e32\u0e23\u0e1b\u0e49\u0e2d\u0e07\u0e01\u0e31\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\" \u203a \"\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e41\u0e2d\u0e1b\u0e1c\u0e48\u0e32\u0e19\u0e44\u0e1f\u0e23\u0e4c\u0e27\u0e2d\u0e25\u0e25\u0e4c\"\n\nk151 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e04\u0e22\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\n\nk152 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e04\u0e22\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d \u00b7 \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e40\u0e21\u0e37\u0e48\u0e2d { $date }\n\nk153 = \u0e40\u0e1b\u0e34\u0e14\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk154 = \u0e40\u0e1b\u0e34\u0e14\u0e2b\u0e19\u0e49\u0e32\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk155 = \u0e40\u0e1b\u0e34\u0e14\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e2b\u0e21\u0e48\n\nk156 = \u0e40\u0e1b\u0e34\u0e14 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk157 = \u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e2b\u0e19\u0e36\u0e48\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e40\u0e23\u0e35\u0e22\u0e01\u0e43\u0e0a\u0e49 journal \u0e44\u0e14\u0e49\u0e17\u0e35\u0e25\u0e30\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23 \u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e2d\u0e37\u0e48\u0e19\u0e01\u0e33\u0e25\u0e31\u0e07\u0e43\u0e0a\u0e49 journal \u0e02\u0e2d\u0e07\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e19\u0e31\u0e49\u0e19 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e23\u0e34\u0e48\u0e21\u0e44\u0e14\u0e49\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e19\u0e31\u0e49\u0e19\u0e2b\u0e22\u0e38\u0e14 journal \u0e2b\u0e23\u0e37\u0e2d\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e2d\u0e2d\u0e01\n\nk158 = journal \u0e02\u0e2d\u0e07\u0e1a\u0e31\u0e0d\u0e0a\u0e35\u0e2d\u0e37\u0e48\u0e19\u0e01\u0e33\u0e25\u0e31\u0e07\u0e17\u0e33\u0e07\u0e32\u0e19\u0e1a\u0e19\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk159 = \u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk160 = \u0e40\u0e2a\u0e23\u0e47\u0e08\u0e2a\u0e34\u0e49\u0e19\n\nk161 = \"{ $label }\" \u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e41\u0e25\u0e49\u0e27\n\nk162 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e41\u0e25\u0e49\u0e27\n\nk163 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e15\u0e2d\u0e1a\u0e1a\u0e19\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19 \u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e0a\u0e48\u0e44\u0e2b\u0e21?\n\nk164 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e15\u0e2d\u0e1a\u0e1a\u0e19\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e31\u0e49\u0e19 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e14\u0e49\u0e08\u0e32\u0e01\u0e17\u0e38\u0e01\u0e17\u0e35\u0e48 \u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e0a\u0e48\u0e44\u0e2b\u0e21?\n\nk165 = \u0e2b\u0e32\u0e01\u0e41\u0e2d\u0e1b solstone \u0e16\u0e32\u0e21 \u0e43\u0e2b\u0e49\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e41\u0e2a\u0e14\u0e07\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e2b\u0e21\u0e32\u0e22\u0e40\u0e14\u0e35\u0e22\u0e27\u0e01\u0e31\u0e19 \u0e41\u0e25\u0e49\u0e27\u0e15\u0e2d\u0e1a\u0e43\u0e19\u0e41\u0e2d\u0e1b \u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e43\u0e0a\u0e48\u0e44\u0e2b\u0e21?\n\nk166 = \u0e40\u0e25\u0e34\u0e01\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07 \u0e2b\u0e23\u0e37\u0e2d\u0e19\u0e33\u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01 \"\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\"\n\nk167 = \u0e40\u0e25\u0e34\u0e01\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e41\u0e25\u0e49\u0e27 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e08\u0e30\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e08\u0e30\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk168 = \u0e40\u0e25\u0e34\u0e01\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\n\nk169 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2d\u0e22\u0e39\u0e48 \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e2d\u0e37\u0e48\u0e19\u0e08\u0e36\u0e07\u0e22\u0e31\u0e07\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e01\u0e31\u0e1a journal \u0e42\u0e14\u0e22\u0e15\u0e23\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e40\u0e1b\u0e34\u0e14\u0e43\u0e2b\u0e49\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07\u0e08\u0e32\u0e01\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e43\u0e19\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22 \u0e2b\u0e23\u0e37\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e08\u0e32\u0e01\u0e17\u0e35\u0e48\u0e43\u0e14\u0e01\u0e47\u0e44\u0e14\u0e49 \u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e22\u0e31\u0e07\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\n\nk170 = \u0e23\u0e2b\u0e31\u0e2a\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk171 = \u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk172 = \u0e2a\u0e41\u0e01\u0e19\u0e23\u0e2b\u0e31\u0e2a\u0e19\u0e35\u0e49\u0e2b\u0e23\u0e37\u0e2d\u0e40\u0e1b\u0e34\u0e14\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e1a\u0e19\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e17\u0e35\u0e48\u0e15\u0e49\u0e2d\u0e07\u0e01\u0e32\u0e23\u0e40\u0e1e\u0e34\u0e48\u0e21\n\nk173 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e1b\u0e34\u0e14\u0e01\u0e32\u0e23\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u2026\n\nk174 = \u0e25\u0e34\u0e07\u0e01\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e09\u0e1e\u0e32\u0e30\u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e41\u0e25\u0e49\u0e27 \u0e43\u0e2b\u0e49\u0e27\u0e32\u0e07\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk175 = \u0e25\u0e34\u0e07\u0e01\u0e4c\u0e19\u0e35\u0e49\u0e43\u0e0a\u0e49\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e44\u0e14\u0e49\u0e40\u0e09\u0e1e\u0e32\u0e30\u0e41\u0e2d\u0e1b solstone \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e04\u0e31\u0e14\u0e25\u0e2d\u0e01\u0e25\u0e34\u0e07\u0e01\u0e4c\u0e41\u0e25\u0e49\u0e27\u0e27\u0e32\u0e07\u0e43\u0e19\u0e41\u0e2d\u0e1b solstone \u0e40\u0e1e\u0e37\u0e48\u0e2d\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\n\nk176 = \u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk177 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\n\nk178 = \u0e2b\u0e19\u0e49\u0e32\u0e2b\u0e25\u0e31\u0e01\n\nk179 = \u0e15\u0e33\u0e41\u0e2b\u0e19\u0e48\u0e07\u0e17\u0e35\u0e48\u0e08\u0e31\u0e14\u0e40\u0e01\u0e47\u0e1a\n\nk180 = \u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk181 = \u0e01\u0e32\u0e23\u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk182 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\n\nk183 = journal \u0e17\u0e35\u0e48\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e01\u0e31\u0e19\n\nk184 = \u0e2d\u0e2d\u0e01\u0e08\u0e32\u0e01 journal\n\nk185 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e2b\u0e22\u0e38\u0e14 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u2026\n\nk186 = \u0e40\u0e1b\u0e34\u0e14\u0e40\u0e04\u0e23\u0e37\u0e2d\u0e02\u0e48\u0e32\u0e22\u0e2a\u0e48\u0e27\u0e19\u0e15\u0e31\u0e27\u0e43\u0e19 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13 \u2192\n\nk187 = \u0e19\u0e33\u0e2d\u0e2d\u0e01\n\nk188 = { $name } \u0e08\u0e30\u0e40\u0e02\u0e49\u0e32\u0e16\u0e36\u0e07 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e04\u0e38\u0e13\u0e08\u0e31\u0e1a\u0e04\u0e39\u0e48\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\u0e44\u0e14\u0e49\u0e43\u0e19\u0e20\u0e32\u0e22\u0e2b\u0e25\u0e31\u0e07\n\nk189 = \u0e19\u0e33\u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e19\u0e35\u0e49\u0e2d\u0e2d\u0e01\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk190 = \u0e19\u0e33 { $name } \u0e2d\u0e2d\u0e01\u0e44\u0e2b\u0e21?\n\nk191 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e43\u0e2b\u0e21\u0e48\n\nk192 = \u0e2a\u0e16\u0e32\u0e19\u0e30\u0e01\u0e32\u0e23\u0e17\u0e33\u0e07\u0e32\u0e19 \u2192\n\nk193 = \u0e41\u0e2d\u0e1b solstone\n\nk194 = \u0e17\u0e33\u0e07\u0e32\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e44\u0e21\u0e42\u0e04\u0e23\u0e42\u0e1f\u0e19 \u0e2b\u0e19\u0e49\u0e32\u0e08\u0e2d \u0e41\u0e25\u0e30\u0e40\u0e2a\u0e35\u0e22\u0e07\u0e08\u0e32\u0e01\u0e04\u0e2d\u0e21\u0e1e\u0e34\u0e27\u0e40\u0e15\u0e2d\u0e23\u0e4c\u0e08\u0e30\u0e1b\u0e34\u0e14\u0e44\u0e27\u0e49\u0e41\u0e22\u0e01\u0e01\u0e31\u0e19\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e04\u0e38\u0e13\u0e08\u0e30\u0e40\u0e1b\u0e34\u0e14\u0e43\u0e0a\u0e49\n\nk195 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk196 = \u0e2a\u0e34\u0e48\u0e07\u0e17\u0e35\u0e48\u0e08\u0e30\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk197 = \u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c journal\n\nk198 = \u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e35\u0e49\u0e17\u0e31\u0e1a\u0e0b\u0e49\u0e2d\u0e19\u0e01\u0e31\u0e1a journal \u0e2d\u0e37\u0e48\u0e19\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e40\u0e25\u0e37\u0e2d\u0e01\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e2d\u0e37\u0e48\u0e19\n\nk199 = \u0e17\u0e38\u0e01\u0e2d\u0e22\u0e48\u0e32\u0e07\u0e17\u0e35\u0e48 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e40\u0e01\u0e47\u0e1a\u0e08\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e43\u0e19\u0e42\u0e1f\u0e25\u0e40\u0e14\u0e2d\u0e23\u0e4c\u0e19\u0e35\u0e49\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk200 = \u0e17\u0e35\u0e48\u0e40\u0e01\u0e47\u0e1a journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk201 = \u0e01\u0e25\u0e31\u0e1a\u0e44\u0e1b\u0e22\u0e31\u0e07 journal \u0e43\u0e19 { $path }\n\nk202 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk203 = \u0e2d\u0e22\u0e39\u0e48\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e41\u0e25\u0e30\u0e40\u0e01\u0e47\u0e1a\u0e17\u0e38\u0e01\u0e2d\u0e22\u0e48\u0e32\u0e07\u0e17\u0e35\u0e48\u0e2a\u0e48\u0e07\u0e40\u0e02\u0e49\u0e32\u0e21\u0e32\n\nk204 = \u0e04\u0e33\u0e02\u0e2d\u0e17\u0e35\u0e48\u0e2a\u0e48\u0e07\u0e44\u0e1b\u0e22\u0e31\u0e07\u0e42\u0e21\u0e40\u0e14\u0e25\u0e08\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49 \u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e25\u0e37\u0e2d\u0e01 \"\u0e14\u0e33\u0e40\u0e19\u0e34\u0e19\u0e01\u0e32\u0e23\u0e15\u0e48\u0e2d\" \u0e23\u0e30\u0e1a\u0e1a\u0e08\u0e30\u0e40\u0e23\u0e34\u0e48\u0e21\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = \u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk209 = \u0e01\u0e39\u0e49\u0e04\u0e37\u0e19\u0e08\u0e32\u0e01\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e2a\u0e33\u0e23\u0e2d\u0e07\n\nk210 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\u0e42\u0e14\u0e22\u0e2d\u0e31\u0e15\u0e42\u0e19\u0e21\u0e31\u0e15\u0e34\u0e2b\u0e25\u0e31\u0e07\u0e08\u0e32\u0e01\u0e04\u0e38\u0e13\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk211 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\n\nk212 = \u0e02\u0e31\u0e49\u0e19\u0e15\u0e2d\u0e19\u0e17\u0e35\u0e48 { $n } \u0e08\u0e32\u0e01 8\n\nk213 = \u0e01\u0e32\u0e23\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e2b\u0e22\u0e38\u0e14\u0e25\u0e07\u0e01\u0e48\u0e2d\u0e19\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk214 = \u0e2d\u0e32\u0e08\u0e43\u0e0a\u0e49\u0e40\u0e27\u0e25\u0e32\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48\n\nk215 = journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e08\u0e30\u0e2d\u0e22\u0e39\u0e48\u0e1a\u0e19\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e27\u0e48\u0e32\u0e08\u0e30\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e41\u0e1a\u0e1a\u0e43\u0e14 \u0e15\u0e31\u0e27\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e19\u0e35\u0e49\u0e01\u0e33\u0e2b\u0e19\u0e14\u0e41\u0e04\u0e48\u0e27\u0e48\u0e32\u0e08\u0e30\u0e43\u0e2b\u0e49\u0e04\u0e34\u0e14\u0e17\u0e35\u0e48\u0e44\u0e2b\u0e19\n\nk216 = \u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\n\nk217 = \u0e0a\u0e48\u0e27\u0e22\u0e43\u0e2b\u0e49 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\u0e17\u0e33\u0e04\u0e27\u0e32\u0e21\u0e40\u0e02\u0e49\u0e32\u0e43\u0e08\u0e2a\u0e34\u0e48\u0e07\u0e17\u0e35\u0e48\u0e40\u0e01\u0e47\u0e1a\u0e44\u0e27\u0e49 \u0e04\u0e38\u0e13\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e44\u0e14\u0e49\u0e27\u0e48\u0e32\u0e08\u0e30\u0e43\u0e2b\u0e49\u0e04\u0e34\u0e14\u0e17\u0e35\u0e48\u0e44\u0e2b\u0e19\u0e23\u0e30\u0e2b\u0e27\u0e48\u0e32\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e2b\u0e23\u0e37\u0e2d\u0e40\u0e25\u0e37\u0e2d\u0e01\u0e20\u0e32\u0e22\u0e2b\u0e25\u0e31\u0e07\n\nk218 = \u0e01\u0e32\u0e23\u0e04\u0e34\u0e14\u0e40\u0e01\u0e34\u0e14\u0e02\u0e36\u0e49\u0e19\u0e17\u0e35\u0e48\u0e44\u0e2b\u0e19?\n\nk219 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk220 = \u0e41\u0e2a\u0e14\u0e07\u0e43\u0e19 File Explorer\n\nk221 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = \u0e40\u0e23\u0e34\u0e48\u0e21\n\nk228 = \u0e40\u0e1b\u0e34\u0e14 journal \u0e40\u0e21\u0e37\u0e48\u0e2d\u0e04\u0e38\u0e13\u0e25\u0e07\u0e0a\u0e37\u0e48\u0e2d\u0e40\u0e02\u0e49\u0e32\u0e43\u0e0a\u0e49\n\nk229 = \u0e01\u0e32\u0e23\u0e40\u0e23\u0e34\u0e48\u0e21\u0e17\u0e33\u0e07\u0e32\u0e19\n\nk230 = \u0e2d\u0e48\u0e32\u0e19\u0e2a\u0e16\u0e32\u0e19\u0e30 journal \u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk231 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e31\u0e49\u0e07\u0e04\u0e48\u0e32\u0e42\u0e21\u0e40\u0e14\u0e25\n\nk232 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e1e\u0e35\u0e0b\u0e35\u0e40\u0e04\u0e23\u0e37\u0e48\u0e2d\u0e07\u0e19\u0e35\u0e49\n\nk233 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e42\u0e21\u0e40\u0e14\u0e25\n\nk234 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e15\u0e23\u0e35\u0e22\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk235 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e40\u0e23\u0e34\u0e48\u0e21 journal \u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\nk236 = \u0e2b\u0e22\u0e38\u0e14\n\nk237 = journal\n\nk238 = \u0e25\u0e2d\u0e07\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk239 = \u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\n\nk240 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e17\u0e35\u0e48\u0e44\u0e21\u0e48\u0e21\u0e35\u0e0a\u0e37\u0e48\u0e2d\n\nk241 = couldn't complete that update action. try again.\n\nk242 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e2d\u0e31\u0e15\u0e42\u0e19\u0e21\u0e31\u0e15\u0e34\n\nk243 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\n\nk244 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e2d\u0e31\u0e15\u0e42\u0e19\u0e21\u0e31\u0e15\u0e34\n\nk245 = \u0e41\u0e2d\u0e1b journal \u0e08\u0e30\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\n\nk246 = \u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $target } \u0e1e\u0e23\u0e49\u0e2d\u0e21\u0e43\u0e2b\u0e49\u0e43\u0e0a\u0e49\u0e07\u0e32\u0e19\u0e41\u0e25\u0e49\u0e27\n\nk247 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk248 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\n\nk249 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u2026\n\nk250 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e41\u0e25\u0e49\u0e27 \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e27\u0e48\u0e32\u0e21\u0e35\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19\u0e43\u0e2b\u0e21\u0e48\u0e01\u0e27\u0e48\u0e32\u0e2b\u0e23\u0e37\u0e2d\u0e44\u0e21\u0e48\u2026\n\nk251 = \u0e17\u0e38\u0e01\u0e27\u0e31\u0e19\n\nk252 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e04\u0e34\u0e14\u0e04\u0e48\u0e32\u0e1a\u0e23\u0e34\u0e01\u0e32\u0e23\u0e15\u0e32\u0e21\u0e1b\u0e23\u0e34\u0e21\u0e32\u0e13\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\n\nk253 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e44\u0e21\u0e48\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e43\u0e2b\u0e49\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\n\nk254 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e01\u0e33\u0e25\u0e31\u0e07\u0e43\u0e0a\u0e49\u0e42\u0e23\u0e21\u0e21\u0e34\u0e48\u0e07\n\nk255 = \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e01\u0e33\u0e25\u0e31\u0e07\u0e23\u0e2d \u0e40\u0e1e\u0e23\u0e32\u0e30\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e17\u0e23\u0e32\u0e1a\u0e27\u0e48\u0e32\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e19\u0e35\u0e49\u0e2d\u0e19\u0e38\u0e0d\u0e32\u0e15\u0e43\u0e2b\u0e49\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\u0e2b\u0e23\u0e37\u0e2d\u0e44\u0e21\u0e48\n\nk256 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\n\nk257 = \u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e08\u0e30\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\u0e08\u0e19\u0e01\u0e27\u0e48\u0e32\u0e08\u0e30\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19\u0e43\u0e2b\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk258 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14 { $target }\n\nk259 = journal \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk260 = journal \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08 \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk261 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08\n\nk262 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk263 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08 \u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk264 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e21\u0e48\u0e2a\u0e33\u0e40\u0e23\u0e47\u0e08\n\nk265 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48 journal \u0e08\u0e30\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e23\u0e34\u0e48\u0e21\u0e41\u0e2d\u0e1b journal \u0e04\u0e23\u0e31\u0e49\u0e07\u0e16\u0e31\u0e14\u0e44\u0e1b\n\nk266 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e43\u0e0a\u0e49\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\u0e41\u0e25\u0e49\u0e27 \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk267 = \u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e40\u0e2a\u0e23\u0e47\u0e08\n\nk268 = \u0e40\u0e23\u0e34\u0e48\u0e21\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49 \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e17\u0e35\u0e48\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e44\u0e27\u0e49\u0e22\u0e31\u0e07\u0e2d\u0e22\u0e39\u0e48\n\nk269 = \u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e23\u0e34\u0e48\u0e21\n\nk270 = journal { $version }\n\nk271 = \u0e1a\u0e48\u0e2d\u0e22\u0e41\u0e04\u0e48\u0e44\u0e2b\u0e19\n\nk272 = \u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e15\u0e2d\u0e19\u0e19\u0e35\u0e49\n\nk273 = \u0e41\u0e2d\u0e1b journal \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\n\nk274 = \u0e01\u0e33\u0e25\u0e31\u0e07\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07 { $downloaded }\n\nk275 = \u0e40\u0e21\u0e37\u0e48\u0e2d\u0e2a\u0e31\u0e01\u0e04\u0e23\u0e39\u0e48\n\nk276 = \u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e40\u0e21\u0e37\u0e48\u0e2d { $relative }\n\nk277 = \u0e17\u0e38\u0e01\u0e40\u0e14\u0e37\u0e2d\u0e19\n\nk278 = \u0e22\u0e31\u0e07\u0e44\u0e21\u0e48\u0e40\u0e04\u0e22\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\n\nk279 = \u0e44\u0e21\u0e48\u0e21\u0e35\u0e01\u0e32\u0e23\u0e2a\u0e48\u0e07\u0e02\u0e49\u0e2d\u0e21\u0e39\u0e25\u0e01\u0e32\u0e23\u0e43\u0e0a\u0e49\u0e07\u0e32\u0e19 \u0e01\u0e32\u0e23\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e08\u0e30\u0e14\u0e36\u0e07\u0e23\u0e32\u0e22\u0e01\u0e32\u0e23\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 \u0e01\u0e32\u0e23\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e43\u0e19\u0e40\u0e1a\u0e37\u0e49\u0e2d\u0e07\u0e2b\u0e25\u0e31\u0e07\u0e08\u0e30\u0e17\u0e33\u0e07\u0e32\u0e19\u0e40\u0e09\u0e1e\u0e32\u0e30\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e01\u0e32\u0e23\u0e40\u0e0a\u0e37\u0e48\u0e2d\u0e21\u0e15\u0e48\u0e2d\u0e44\u0e21\u0e48\u0e21\u0e35\u0e02\u0e49\u0e2d\u0e08\u0e33\u0e01\u0e31\u0e14\n\nk280 = \u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19 { $downloaded } \u0e41\u0e25\u0e49\u0e27 journal \u0e08\u0e30\u0e15\u0e34\u0e14\u0e15\u0e31\u0e49\u0e07\u0e40\u0e21\u0e37\u0e48\u0e2d\u0e40\u0e23\u0e34\u0e48\u0e21\u0e41\u0e2d\u0e1b journal \u0e04\u0e23\u0e31\u0e49\u0e07\u0e16\u0e31\u0e14\u0e44\u0e1b\n\nk281 = \u0e25\u0e2d\u0e07\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk282 = \u0e25\u0e2d\u0e07\u0e14\u0e32\u0e27\u0e19\u0e4c\u0e42\u0e2b\u0e25\u0e14\u0e2d\u0e35\u0e01\u0e04\u0e23\u0e31\u0e49\u0e07\n\nk283 = \u0e1a\u0e34\u0e25\u0e14\u0e4c\u0e19\u0e35\u0e49\u0e15\u0e23\u0e27\u0e08\u0e2a\u0e2d\u0e1a\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e40\u0e2d\u0e07\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk284 = \u0e43\u0e0a\u0e49\u0e01\u0e32\u0e23\u0e2d\u0e31\u0e1b\u0e40\u0e14\u0e15\u0e44\u0e21\u0e48\u0e44\u0e14\u0e49\n\nk285 = journal \u0e40\u0e1b\u0e47\u0e19\u0e40\u0e27\u0e2d\u0e23\u0e4c\u0e0a\u0e31\u0e19\u0e25\u0e48\u0e32\u0e2a\u0e38\u0e14\u0e41\u0e25\u0e49\u0e27\n\nk286 = \u0e17\u0e38\u0e01\u0e2a\u0e31\u0e1b\u0e14\u0e32\u0e2b\u0e4c\n\nk287 = \u0e40\u0e01\u0e34\u0e14\u0e2d\u0e30\u0e44\u0e23\u0e02\u0e36\u0e49\u0e19\n\nk288 = \u0e2d\u0e38\u0e1b\u0e01\u0e23\u0e13\u0e4c\u0e02\u0e2d\u0e07\u0e04\u0e38\u0e13\n\n",
"my": "k0 = \u1005\u1000\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\n\nk1 = \u1010\u102c\u1019\u102e\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\n\nk2 = \u1018\u102c\u1010\u1005\u103a\u1001\u102f\u1019\u103e \u1014\u1031\u101b\u102c\u1019\u101b\u103d\u103e\u1031\u1037\u1015\u102b\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1024\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1021\u1019\u103c\u1032\u101b\u103e\u102d\u1001\u1032\u1037\u101e\u100a\u103a\u104b\n\nk3 = \u1021\u101b\u1014\u103a\u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u1001\u103c\u1004\u103a\u1038\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1000\u102c\u1000\u103d\u101a\u103a\u1015\u1031\u1038\u101e\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1015\u102b\u104b\n\nk4 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\n\nk5 = solstone\n\nk6 = \u1018\u101b\u1031\u102c\u1000\u103a\u1007\u102c \u1019\u1015\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk7 = \u1015\u103c\u102e\u1038\u101e\u103d\u102c\u1038\u101c\u103b\u103e\u1004\u103a \u1024\u101d\u1004\u103a\u1038\u1012\u102d\u102f\u1038\u1000 \u1014\u1031\u102c\u1000\u103a\u1021\u1006\u1004\u1037\u103a\u101e\u102d\u102f\u1037 \u101b\u1031\u102c\u1000\u103a\u1019\u100a\u103a\u104b\n\nk8 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1018\u101b\u1031\u102c\u1000\u103a\u1007\u102c\u1010\u103d\u1004\u103a \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1015\u102b\n\nk9 = \u1015\u101a\u103a\u1016\u103b\u1000\u103a\n\nk10 = \u101b\u103d\u1031\u1038\n\nk11 = \u1015\u102d\u1010\u103a\n\nk12 = \u1024\u101e\u100a\u103a\u1019\u103e\u102c \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103c\u1005\u103a\u101e\u100a\u103a\n\nk13 = \u1006\u1000\u103a\u101c\u102f\u1015\u103a\n\nk14 = solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101c\u102f\u1015\u103a\n\nk15 = \u1000\u1030\u1038\u101a\u1030\u1015\u103c\u102e\u1038 \u2713\n\nk16 = \u1000\u1030\u1038\u101a\u1030\u1015\u103c\u102e\u1038\n\nk17 = \u1000\u1030\u1038\u101a\u1030\n\nk18 = \u1000\u1030\u1038\u101a\u1030\u1019\u101b\u1015\u102b\u104b \u1005\u102c\u101e\u102c\u1038\u1000\u102d\u102f \u101b\u103d\u1031\u1038\u1015\u103c\u102e\u1038 \u1000\u1030\u1038\u101a\u1030\u1015\u102b\u104b\n\nk19 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a \u1000\u1030\u1038\u101a\u1030\n\nk20 = { $time } \u1021\u1000\u103c\u102c\u1010\u103d\u1004\u103a \u101e\u1000\u103a\u1010\u1019\u103a\u1038\u1000\u102f\u1014\u103a\u1019\u100a\u103a\n\nk21 = \u1005\u1000\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1015\u102b\u1000 \u1011\u102d\u102f\u1005\u1000\u103a\u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u100a\u103a\u104b\n\nk22 = \u1005\u1000\u103a \u1019\u101b\u103e\u102d\u101e\u1031\u1038\u1015\u102b\n\nk23 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\n\nk24 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk25 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1015\u103c\u102e\u1038\u1019\u103e \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk26 = \u1002\u103b\u102c\u1014\u101a\u103a \u1019\u101c\u100a\u103a\u1015\u1010\u103a\u1015\u102b\n\nk27 = \u1021\u1001\u103c\u102c\u1038\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u1005\u103a\u1001\u102f\n\nk28 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\n\nk29 = \u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1012\u1005\u103a\u1001\u103a\u1015\u1019\u102c\u100f\n\nk30 = \u1019\u101c\u100a\u103a\u1015\u1010\u103a\u1015\u102b\n\nk31 = \u1019\u101c\u100a\u103a\u1015\u1010\u103a\u1015\u102b\n\nk32 = \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk33 = \u1005\u1010\u1004\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk34 = \u101b\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk35 = \u101b\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk36 = windows \u1021\u1010\u103d\u1000\u103a solstone \u1021\u1000\u103a\u1015\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk37 = { $total } \u1001\u102f\u1021\u1014\u1000\u103a { $done } \u1001\u102f\n\nk38 = task_installed \u101e\u100a\u103a boolean \u1016\u103c\u1005\u103a\u101b\u1019\u100a\u103a\n\nk39 = \u1021\u1000\u103c\u1031\u102c\u1004\u103a\u1038\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1019\u1015\u103c\u1031\u102c\u1015\u102b\n\nk40 = { \"solstone journal\" } \u1000\u102d\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1019\u101b\u1015\u102b: { $error }\n\nk41 = \u1024\u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101e\u100a\u103a \u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1015\u103c\u1004\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk42 = \u1005\u102e\u1038\u1006\u1004\u103a\u1038\u1019\u103e\u102f \u101b\u100a\u103a\u101b\u103d\u101a\u103a\u1001\u103b\u1000\u103a { $intent } \u1000\u102d\u102f \u1019\u101e\u102d\u1015\u102b\n\nk43 = \u1011\u102d\u102f\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk44 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101b\u102c \u1014\u1031\u101b\u102c\u1000\u102d\u102f \u101b\u103d\u1031\u1038\u1015\u102b\n\nk45 = solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\u1015\u103c\u102e\u1038\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u101b\u1014\u103a \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk46 = \u1021\u1000\u103a\u1015\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1000\u103b\u1031\u102c\u103a\u1019\u101b\u1015\u102b\u104b \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u101b\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1015\u103c\u102e\u1038 \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk47 = solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101c\u102f\u1015\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk48 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036\u1000\u102d\u102f \u1018\u102d\u102f\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1016\u103c\u1005\u103a \u1019\u101b\u101b\u103e\u102d\u1015\u102b\n\nk49 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036 \u1019\u103b\u102c\u1038\u101c\u103d\u1014\u103a\u1038\u101e\u100a\u103a\n\nk50 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036\u1019\u103b\u102c\u1038 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk51 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk52 = \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a \u1021\u101b\u103d\u101a\u103a\u1021\u1005\u102c\u1038 \u1019\u101b\u103e\u102d\u1015\u102b\n\nk53 = { $side } px \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1015\u102f\u1036\u1000 { $side } px PNG \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk54 = \u1019\u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u1021\u101b\u103d\u101a\u103a\u1021\u1005\u102c\u1038 { $side }\n\nk55 = \u101a\u1004\u103a\u1038\u101e\u100a\u103a \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u101c\u102d\u1015\u103a\u1005\u102c \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk56 = \u1002\u103b\u102c\u1014\u101a\u103a \u1019\u1010\u102f\u1036\u1037\u1015\u103c\u1014\u103a\u1015\u102b\n\nk57 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 { $status } \u101f\u102f \u1015\u103c\u1014\u103a\u1016\u103c\u1031\u101e\u100a\u103a\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1000 \u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1015\u103c\u1004\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk60 = \u1021\u1001\u103c\u102c\u1038 \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1001\u103b\u1000\u103a\u1010\u1005\u103a\u1001\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1014\u1031\u1015\u103c\u102e\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1015\u103c\u102e\u1038\u1006\u102f\u1036\u1038\u101e\u100a\u103a\u1021\u1011\u102d \u1005\u1031\u102c\u1004\u1037\u103a\u1015\u103c\u102e\u1038 \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk61 = \u1024\u1005\u102c\u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1000\u102d\u102f \u1021\u1000\u103a\u1015\u103a\u1000 \u1016\u103d\u1004\u1037\u103a\u1019\u1015\u1031\u1038\u1015\u102b\n\nk62 = \u101a\u1004\u103a\u1038\u101e\u100a\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk63 = on \u1015\u102b\u101b\u102c\u1019\u102e\u1010\u102c \u1019\u1015\u102b\u1015\u102b\n\nk64 = \u1002\u103b\u102c\u1014\u101a\u103a\u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u104d\u1019\u101b\u1015\u102b\u104b \u1021\u1000\u103a\u1015\u103a \u1006\u1000\u103a\u1010\u1004\u103a\u1016\u102d\u102f\u1004\u103a\u1000\u102d\u102f \u1005\u1005\u103a\u1015\u103c\u102e\u1038 \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk65 = \u1019\u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u101c\u103d\u103e\u1032\u1015\u102d\u102f\u1037\u101b\u102c\u1014\u1031\u101b\u102c\n\nk66 = \u1010\u1031\u102c\u1004\u103a\u1038\u1006\u102d\u102f\u1001\u103b\u1000\u103a { $command } \u1000\u102d\u102f \u1019\u101e\u102d\u1015\u102b\n\nk67 = { $method } { $path } \u101e\u100a\u103a \u1021\u1000\u103a\u1015\u103a\u101e\u102f\u1036\u1038 \u1002\u103b\u102c\u1014\u101a\u103a \u101c\u1019\u103a\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\n\nk68 = \u1024 PC \u1010\u103d\u1004\u103a Microsoft Edge WebView2 Runtime \u1019\u101b\u103e\u102d\u1015\u102b\u104b Microsoft \u1011\u1036\u1019\u103e WebView2 Runtime \u1000\u102d\u102f \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1015\u103c\u102e\u1038 journal \u1000\u102d\u102f \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk69 = \u1024\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1010\u103d\u1004\u103a \u1005\u1000\u103a\u101e\u102f\u1036\u1038 \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1001\u103b\u1000\u103a\u1019\u103b\u102c\u1038 \u1019\u101b\u1015\u102b\n\nk70 = \u1002\u103b\u102c\u1014\u101a\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u1019\u102e solstone \u1021\u1000\u103a\u1015\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1015\u102b\u104b\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u102c\u101e\u102c\u1038\u104f JSON \u1019\u1019\u103e\u1014\u103a\u1015\u102b: { $error }\n\nk73 = \u1024\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1006\u1004\u1037\u103a\u1005\u1009\u103a \u1019\u101b\u1015\u102b\n\nk74 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b: { $error }\n\nk75 = \u1002\u103b\u102c\u1014\u101a\u103a\u104f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031\u1000\u102d\u102f \u1016\u1010\u103a\u1019\u101b\u1015\u102b\n\nk76 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1019\u1015\u103c\u102e\u1038\u1015\u102b\n\nk77 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1019\u1015\u103c\u102e\u1038\u1015\u102b: { $error }\n\nk78 = windows \u1000 { $target } \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\n\nk79 = couldn't open that folder.\n\nk80 = \u1005\u1014\u1005\u103a\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u1037\u103a \u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b (windows \u1021\u1019\u103e\u102c\u1038 { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = \u1005\u1014\u1005\u103a\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u1037\u103a \u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u1019\u101b\u1015\u102b (windows \u1021\u1019\u103e\u102c\u1038 { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1021\u1001\u103c\u1031\u1021\u1014\u1031 \u1019\u1016\u1031\u102c\u103a\u1015\u103c\u1015\u102b\n\nk85 = \u1019\u1019\u103b\u103e\u1031\u102c\u103a\u101c\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1001\u103c\u1031\u1021\u1014\u1031 \u1016\u103d\u1032\u1037\u1005\u100a\u103a\u1038\u1015\u102f\u1036 { $schema }\n\nk86 = \u1024\u1021\u1006\u1004\u1037\u103a\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk87 = \u1010\u102c\u1019\u102e\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b: { $error }\n\nk88 = \u1019\u101e\u102d\u101e\u1031\u102c \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f \u101b\u103d\u1031\u1038\u1001\u103b\u101a\u103a\u1001\u103b\u1000\u103a\n\nk89 = \u1024\u1005\u1000\u103a\u1010\u103d\u1004\u103a \u1005\u1000\u103a\u1010\u103d\u1004\u103a\u1038 \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f \u1019\u101b\u1015\u102b\n\nk90 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000 \u104e\u1004\u103a\u1038\u104f \u101d\u1004\u103a\u1038\u1012\u102d\u102f\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\u104b{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = \u1021\u1001\u103c\u1031\u1021\u1014\u1031\n\nk93 = \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk94 = \u1024\u1021\u1000\u103a\u1015\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101c\u100a\u103a\u1015\u1010\u103a\u1005\u1031\u101e\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a\u1000 \u1018\u101b\u1031\u102c\u1000\u103a\u1007\u102c\u1011\u1032\u1010\u103d\u1004\u103a \u1015\u103d\u1004\u1037\u103a\u101e\u100a\u103a\u104b\n\nk95 = \u1002\u103b\u102c\u1014\u101a\u103a \u1021\u1000\u103b\u1009\u103a\u1038\u1001\u103b\u102f\u1015\u103a\n\nk96 = \u1002\u103b\u102c\u1014\u101a\u103a \u1010\u103d\u1031\u1037\u101b\u103e\u102d\u101e\u100a\u103a\n\nk97 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a { $relative }\n\nk98 = \u1001\u102f\u1014\u1000 \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1011\u102c\u1038\u101e\u100a\u103a\n\nk99 = \u1001\u102f\u1014\u1000 \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1011\u102c\u1038\u101e\u100a\u103a \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk100 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a { $relative } \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk101 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a \u1019\u101e\u102d\u1015\u102b\n\nk102 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1010\u103d\u1031\u1037\u101b\u103e\u102d\u1001\u103b\u102d\u1014\u103a \u1019\u101e\u102d\u1015\u102b \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk103 = \u1005\u1000\u103a\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1021\u101e\u1005\u103a \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk104 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a \u101e\u1000\u103a\u1010\u1019\u103a\u1038\u1000\u102f\u1014\u103a\u101e\u103d\u102c\u1038\u101e\u100a\u103a\n\nk105 = \u1016\u102d\u102f\u1004\u103a\u101e\u102d\u1019\u103a\u1038\u101b\u102c \u1014\u1031\u101b\u102c\n\nk106 = \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101b\u1014\u103a solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u101e\u1010\u103a\u1015\u102b \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1011\u102d\u102f\u1021\u1006\u1004\u1037\u103a\u1000\u102d\u102f \u1000\u103b\u1031\u102c\u103a\u1015\u102b\u104b \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1014\u1031\u102c\u1000\u103a\u1019\u103e \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk107 = \u1021\u1000\u103a\u1015\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1000\u103b\u1031\u102c\u103a\n\nk108 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1019\u100a\u103a\u104b\n\nk109 = \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u104f \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1000\u102d\u102f \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u1015\u103c\u1014\u103a\u101a\u1030\u101c\u103b\u103e\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u101e\u1005\u103a\u1000 \u101a\u1004\u103a\u1038\u1019\u102d\u1010\u1039\u1010\u1030\u1000\u102d\u102f \u1006\u1000\u103a\u101e\u102f\u1036\u1038\u1019\u100a\u103a\u104b \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u103d\u1004\u103a \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1019\u1001\u103b\u1004\u103a\u1038 \u1021\u101b\u1014\u103a\u101e\u102d\u1019\u103a\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1019\u100a\u103a\u104b\n\nk110 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1001\u103c\u102c\u1038\u1002\u103b\u102c\u1014\u101a\u103a\u1019\u103b\u102c\u1038\n\nk111 = \u1014\u103e\u1005\u103a\u1001\u102f\u101c\u102f\u1036\u1038\u1010\u103d\u1004\u103a \u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038 \u1010\u1030\u101e\u1016\u103c\u1004\u1037\u103a \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000 \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u1037\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u100a\u103a\u104b\n\nk112 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a sol pbc \u101c\u100a\u103a\u1015\u1010\u103a\u1015\u1031\u1038\u101e\u100a\u1037\u103a \u1024 \u1000\u102f\u1012\u103a\u101d\u103e\u1000\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1000\u102d\u102f \u1019\u103b\u103e\u101e\u102f\u1036\u1038\u101e\u100a\u103a\u104b \u1010\u1005\u103a\u1001\u102f\u101e\u102c \u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1010\u103d\u1004\u103a \u1021\u101b\u1014\u103a\u101e\u102d\u1019\u103a\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u102b\u1000 \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1010\u103d\u1004\u103a \u1015\u103c\u1014\u103a\u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk113 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u101e\u1005\u103a \u1005\u1010\u1004\u103a\n\nk114 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101c\u1032\u1018\u1032 \u1000\u103b\u1014\u103a\u1019\u100a\u103a\u104b \u1014\u1031\u102c\u1000\u103a\u1010\u1005\u103a\u1006\u1004\u1037\u103a\u1010\u103d\u1004\u103a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u104b \u1011\u102d\u102f\u1021\u1006\u1004\u1037\u103a\u1010\u103d\u1004\u103a \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1019\u103e \u1015\u103c\u1014\u103a\u101a\u1030\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk115 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u101e\u1005\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk116 = \u1002\u103b\u102c\u1014\u101a\u103a \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u103c\u102e\u1038 \u104e\u1004\u103a\u1038\u104f \u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u1011\u1032\u1010\u103d\u1004\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101c\u1032\u1018\u1032 \u1000\u103b\u1014\u103a\u1019\u100a\u103a\u104b \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1005\u1009\u103a \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1019\u103e \u1015\u103c\u1014\u103a\u101a\u1030\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1015\u103c\u1014\u103a\u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk117 = \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101e\u102f\u1036\u1038\n\nk118 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1019\u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101c\u1032\u1018\u1032 \u1000\u103b\u1014\u103a\u1019\u100a\u103a\u104b \u1011\u102d\u102f\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1015\u103c\u1014\u103a\u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk119 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101e\u102f\u1036\u1038\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk120 = \u1024\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u101e\u102f\u1036\u1038\n\nk121 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u1014\u103a\u1010\u102e\u1038\u101c\u102d\u102f\u1000\u103a\u101b\u1021\u1031\u102c\u1004\u103a\n\nk122 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\n\nk123 = \u1021\u1019\u103e\u1010\u103a\u1010\u101b\u1019\u103b\u102c\u1038\u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1006\u1000\u103a\u101b\u103e\u102d\u1014\u1031\u101e\u100a\u103a\u104b \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a\u101e\u100a\u103a \u1005\u1000\u103a\u1010\u102d\u102f\u1004\u103a\u1038\u1010\u103d\u1004\u103a PIN \u1019\u1015\u102b\u1018\u1032 \u1015\u103d\u1004\u1037\u103a\u1019\u100a\u103a\u104b\n\nk124 = PIN \u1016\u101a\u103a\u101b\u103e\u102c\u1038\n\nk125 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u104d\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk126 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\u104b\n\nk127 = \u1012\u1000\u103a\u101b\u103e\u103a\u1018\u102f\u1010\u103a PIN \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk128 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u104a \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u1019\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u101b\u101e\u1031\u1038\u1015\u102b\n\nk129 = { $first }\u104a { $second } \u00b7 { $words }\n\nk130 = \u101e\u1004\u1037\u103a\u00b7\u1002\u103b\u102c\u1014\u101a\u103a\n\nk131 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u104a \u101a\u1001\u102f \u1019\u101b\u1014\u102d\u102f\u1004\u103a\u1015\u102b\n\nk132 = \u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u00b7\u1019\u101b\u1014\u102d\u102f\u1004\u103a\n\nk133 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk134 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1015\u103c\u102f\u1015\u103c\u1004\u103a\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1015\u103c\u1014\u103a\u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1015\u102b\u104b \u1015\u103c\u102e\u1038\u101c\u103b\u103e\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1014\u103a\u1005\u1010\u1004\u103a\u1015\u102b\u104b\n\nk135 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1015\u102d\u1010\u103a\u1019\u100a\u103a\u101c\u102c\u1038\u104b \u101a\u1001\u102f \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1019\u103e\u1010\u1005\u103a\u1006\u1004\u1037\u103a \u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1005\u1000\u103a\u1010\u102d\u102f\u1004\u103a\u1038 \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1015\u103c\u1010\u103a\u1019\u100a\u103a\u104b\n\nk136 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1015\u102d\u1010\u103a\n\nk137 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk138 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a \u1016\u103d\u1004\u1037\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1000 \u1021\u1001\u103c\u102c\u1038\u1005\u1000\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u1000\u102d\u102f\u101c\u100a\u103a\u1038 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1016\u102f\u1014\u103a\u1038 \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1021\u1001\u103c\u102c\u1038\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1000\u102d\u102f \u1000\u102d\u102f\u101a\u103a\u1015\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk139 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1024\u1014\u1031\u101b\u102c\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a \u1016\u103d\u1004\u1037\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1000 \u1021\u1001\u103c\u102c\u1038\u1005\u1000\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u1000\u102d\u102f\u101c\u100a\u103a\u1038 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1016\u102f\u1014\u103a\u1038 \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1021\u1001\u103c\u102c\u1038\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1000\u102d\u102f \u1000\u102d\u102f\u101a\u103a\u1015\u102d\u102f\u1004\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1019\u103e \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b \u1011\u102d\u102f\u1037\u1014\u1031\u102c\u1000\u103a journal \u1000 \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1000\u102d\u102f \u101e\u102f\u1036\u1038\u1001\u103d\u1004\u1037\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d windows \u1000 \u1019\u1031\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u101e\u102c\u1019\u1014\u103a\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u1016\u103c\u1005\u103a\u101c\u103b\u103e\u1004\u103a \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u101b\u1019\u100a\u103a\u104b\n\nk140 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1001\u103c\u1004\u103a\u1038 \u101b\u103e\u102d\u1019\u101b\u103e\u102d\u1000\u102d\u102f \u1015\u103c\u1031\u102c\u1004\u103a\u1038\u104d \u1019\u101b\u1001\u1032\u1037\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104b\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000 \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101a\u1001\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u1015\u102b\u104b\n\nk143 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk144 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1006\u1000\u103a\u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b\n\nk145 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b windows \u1000 \u1019\u1019\u1031\u1038\u1001\u1032\u1037\u1018\u1032 \u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u101e\u1031\u1038\u101c\u103b\u103e\u1004\u103a windows \u1010\u103d\u1004\u103a \u101a\u1001\u1004\u103a\u1000 \u101b\u103d\u1031\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u101b\u102c\u1000 journal \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1006\u102d\u102f\u1037\u1011\u102c\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 Windows Security \u1011\u1032\u101b\u103e\u102d Firewall & network protection \u203a Allow an app through firewall \u1010\u103d\u1004\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk146 = \u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1016\u103d\u1004\u1037\u103a\n\nk147 = \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1010\u1030\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1010\u102d\u102f\u1000\u103a\u101b\u102d\u102f\u1000\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk148 = \u1010\u1030\u100a\u102e\u101e\u100a\u1037\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1010\u102d\u102f\u1000\u103a\u101b\u102d\u102f\u1000\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b windows \u1000 \u1019\u1019\u1031\u1038\u1001\u1032\u1037\u1018\u1032 \u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u101e\u1031\u1038\u101c\u103b\u103e\u1004\u103a windows \u1010\u103d\u1004\u103a \u101a\u1001\u1004\u103a\u1000 \u101b\u103d\u1031\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u101b\u102c\u1000 journal \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1006\u102d\u102f\u1037\u1011\u102c\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 Windows Security \u1011\u1032\u101b\u103e\u102d Firewall & network protection \u203a Allow an app through firewall \u1010\u103d\u1004\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk149 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1011\u102d\u102f\u1006\u1000\u103a\u1010\u1004\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u101c\u103b\u103e\u1004\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a\u101c\u100a\u103a\u1038 \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u102d\u1010\u103a\u1019\u100a\u103a\u104b\n\nk150 = \"\u101e\u1004\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\" \u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1005\u1009\u103a \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a \u1016\u103d\u1004\u1037\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u101b\u103e\u102d \u1021\u1031\u1038\u1002\u103b\u1004\u1037\u103a\u1019\u103b\u102c\u1038\u1010\u103d\u1004\u103a \u1011\u102d\u102f\u1006\u1000\u103a\u1010\u1004\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u101c\u103b\u103e\u1004\u103a \u1011\u102d\u102f\u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a\u101c\u100a\u103a\u1038 \u1002\u103b\u102c\u1014\u101a\u103a \u1015\u102d\u1010\u103a\u1019\u100a\u103a\u104b windows \u1000 \u1019\u1019\u1031\u1038\u1001\u1032\u1037\u1018\u1032 \u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u101b\u101e\u1031\u1038\u101c\u103b\u103e\u1004\u103a windows \u1010\u103d\u1004\u103a \u101a\u1001\u1004\u103a\u1000 \u101b\u103d\u1031\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a\u1021\u101b\u102c\u1000 journal \u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1006\u102d\u102f\u1037\u1011\u102c\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1005\u102e\u1019\u1036\u1001\u1014\u1037\u103a\u1001\u103d\u1032\u101e\u1030\u1000 Windows Security \u1011\u1032\u101b\u103e\u102d Firewall & network protection \u203a Allow an app through firewall \u1010\u103d\u1004\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk151 = \u1010\u1005\u103a\u1001\u102b\u1019\u103b\u103e \u1019\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1016\u1030\u1038\u1015\u102b\n\nk152 = \u1010\u1005\u103a\u1001\u102b\u1019\u103b\u103e \u1019\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1016\u1030\u1038\u1015\u102b \u00b7 { $date } \u1010\u103d\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u100a\u103a\n\nk153 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030 \u1016\u103d\u1004\u1037\u103a\n\nk154 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u102c\u1019\u103b\u1000\u103a\u1014\u103e\u102c \u1016\u103d\u1004\u1037\u103a\n\nk155 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1021\u101e\u1005\u103a \u1016\u103d\u1004\u1037\u103a\n\nk156 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\n\nk157 = \u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u1010\u103d\u1004\u103a \u1010\u1005\u103a\u1000\u103c\u102d\u1019\u103a\u101c\u103b\u103e\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1010\u1005\u103a\u1001\u102f\u101e\u102c \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1024\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1001\u103c\u102c\u1038\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u1010\u1005\u103a\u1001\u102f\u1000 \u104e\u1004\u103a\u1038\u104f\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101c\u100a\u103a\u1015\u1010\u103a\u1005\u1031\u1011\u102c\u1038\u101e\u100a\u103a\u104b \u1011\u102d\u102f\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101b\u1015\u103a\u101c\u102d\u102f\u1000\u103a\u101e\u100a\u1037\u103a\u1021\u1001\u102b \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1005\u1014\u1005\u103a\u1019\u103e \u1011\u103d\u1000\u103a\u101e\u100a\u1037\u103a\u1021\u1001\u102b \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk158 = \u1024\u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1010\u103d\u1004\u103a \u1021\u1001\u103c\u102c\u1038\u1021\u1000\u1031\u102c\u1004\u1037\u103a\u104f \u1002\u103b\u102c\u1014\u101a\u103a \u101c\u100a\u103a\u1015\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk159 = \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\n\nk160 = \u1015\u103c\u102e\u1038\u1015\u103c\u102e\n\nk161 = \"{ $label }\" \u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101a\u1001\u102f \u101d\u1004\u103a\u101b\u1031\u102c\u1000\u103a\u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\n\nk162 = \u1005\u1000\u103a\u1021\u101e\u1005\u103a\u1010\u1005\u103a\u101c\u102f\u1036\u1038\u101e\u100a\u103a \u101a\u1001\u102f \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u1015\u103c\u102e\n\nk163 = \u1011\u102d\u102f\u1005\u1000\u103a\u1010\u103d\u1004\u103a \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1015\u103c\u1011\u102c\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1005\u1000\u103a\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1016\u103c\u1031\u1015\u102b\u104b \u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u1032\u1037\u1001\u103c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\u101e\u101c\u102c\u1038\u104b\n\nk164 = \u1011\u102d\u102f\u1005\u1000\u103a\u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1015\u103c\u1011\u102c\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u1016\u103c\u1031\u1015\u102b\u104b \u1011\u102d\u102f\u1005\u1000\u103a\u101e\u100a\u103a \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1019\u103e\u1019\u1006\u102d\u102f \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u1032\u1037\u1001\u103c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\u101e\u101c\u102c\u1038\u104b\n\nk165 = solstone \u1021\u1000\u103a\u1015\u103a\u1000 \u1019\u1031\u1038\u101c\u103b\u103e\u1004\u103a \u1024\u1021\u1019\u103e\u1010\u103a\u1021\u101e\u102c\u1038\u1021\u1010\u102d\u102f\u1004\u103a\u1038 \u1015\u103c\u1011\u102c\u1038\u1000\u103c\u1031\u102c\u1004\u103a\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u103c\u102e\u1038 \u1011\u102d\u102f\u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a\u1015\u1004\u103a \u1016\u103c\u1031\u1015\u102b\u104b \u1000\u102d\u102f\u101a\u103a\u1010\u102d\u102f\u1004\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u1032\u1037\u1001\u103c\u1004\u103a\u1038 \u1019\u101f\u102f\u1010\u103a\u1015\u102b\u101e\u101c\u102c\u1038\u104b\n\nk166 = \u1024\u1005\u1000\u103a\u1000\u102d\u102f \u1010\u103d\u1032\u1016\u103c\u102f\u1010\u103a\u1019\u101b\u1015\u102b\u104b \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1011\u1032\u1019\u103e \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1015\u102b\u104b\n\nk167 = \u1010\u103d\u1032\u1016\u103c\u102f\u1010\u103a\u1015\u103c\u102e\u1038\u1015\u103c\u102e\u104b \u1015\u103c\u1014\u103a\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1019\u103e\u101e\u102c \u1011\u102d\u102f\u1005\u1000\u103a\u1000 \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u1019\u100a\u103a\u104b\n\nk168 = \u1024\u1005\u1000\u103a\u1000\u102d\u102f \u1010\u103d\u1032\u1016\u103c\u102f\u1010\u103a\n\nk169 = \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u101e\u1016\u103c\u1004\u1037\u103a \u1021\u1001\u103c\u102c\u1038\u1005\u1000\u103a\u1000 \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1010\u102d\u102f\u1000\u103a\u101b\u102d\u102f\u1000\u103a \u1019\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b \u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1005\u1000\u103a\u1019\u103b\u102c\u1038\u1021\u1010\u103d\u1000\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1019\u103e\u1019\u1006\u102d\u102f \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1000\u102d\u102f\u1019\u1030 \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk170 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1000\u102f\u1012\u103a\n\nk171 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u103c\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1019\u101b\u1015\u102b\n\nk172 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1019\u100a\u1037\u103a\u1005\u1000\u103a\u1010\u103d\u1004\u103a \u1024\u1000\u102f\u1012\u103a\u1000\u102d\u102f \u1005\u1000\u1004\u103a\u1016\u1010\u103a\u1015\u102b\u104a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1015\u102b\u104b\n\nk173 = \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1001\u103c\u1004\u103a\u1038\u1000\u102d\u102f \u1016\u103d\u1004\u1037\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk174 = \u1024\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1000\u1030\u1038\u101a\u1030\u1011\u102c\u1038\u1015\u103c\u102e\u1038\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a solstone \u1021\u1000\u103a\u1015\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1000\u1030\u1038\u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk175 = \u1024\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d solstone \u1021\u1000\u103a\u1015\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101e\u102f\u1036\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b \u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u101b\u1014\u103a \u101c\u1004\u1037\u103a\u1001\u103a\u1000\u102d\u102f \u1000\u1030\u1038\u101a\u1030\u1015\u103c\u102e\u1038 solstone \u1021\u1000\u103a\u1015\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u1000\u1030\u1038\u1011\u100a\u1037\u103a\u1015\u102b\u104b\n\nk176 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\n\nk177 = \u1005\u1000\u103a\u1019\u103b\u102c\u1038\n\nk178 = \u1015\u1004\u103a\u1019\n\nk179 = \u1016\u102d\u102f\u1004\u103a\u101e\u102d\u1019\u103a\u1038\u101b\u102c \u1014\u1031\u101b\u102c\n\nk180 = \u101c\u100a\u103a\u1015\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031\n\nk181 = \u1005\u1010\u1004\u103a\u1019\u103e\u102f\n\nk182 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038\n\nk183 = \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1019\u103b\u102c\u1038\n\nk184 = journal \u1019\u103e \u1011\u103d\u1000\u103a\n\nk185 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101b\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u2026\n\nk186 = \u1002\u103b\u102c\u1014\u101a\u103a\u1011\u1032\u1010\u103d\u1004\u103a \u101e\u102e\u1038\u101e\u1014\u1037\u103a\u1000\u103d\u1014\u103a\u101b\u1000\u103a \u1016\u103d\u1004\u1037\u103a \u2192\n\nk187 = \u1016\u101a\u103a\u101b\u103e\u102c\u1038\n\nk188 = { $name } \u101e\u100a\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u101d\u1004\u103a\u101b\u1031\u102c\u1000\u103a\u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1001\u103d\u1004\u1037\u103a \u1006\u102f\u1036\u1038\u101b\u103e\u102f\u1036\u1038\u1019\u100a\u103a\u104b \u1014\u1031\u102c\u1000\u103a\u1019\u103e \u1011\u1015\u103a\u1010\u103d\u1032\u1001\u103b\u102d\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk189 = \u1024\u1005\u1000\u103a\u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1019\u101b\u1015\u102b\n\nk190 = { $name } \u1000\u102d\u102f \u1016\u101a\u103a\u101b\u103e\u102c\u1038\u1019\u100a\u103a\u101c\u102c\u1038\u104b\n\nk191 = \u1015\u103c\u1014\u103a\u1005\u1010\u1004\u103a\n\nk192 = \u101c\u100a\u103a\u1015\u1010\u103a\u1019\u103e\u102f \u1021\u1001\u103c\u1031\u1021\u1014\u1031 \u2192\n\nk193 = solstone \u1021\u1000\u103a\u1015\u103a\n\nk194 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u1021\u101c\u102f\u1015\u103a\u101c\u102f\u1015\u103a\u101e\u100a\u103a\u104b \u1019\u102d\u102f\u1000\u103a\u1001\u101b\u102d\u102f\u1016\u102f\u1014\u103a\u1038\u104a \u1019\u103b\u1000\u103a\u1014\u103e\u102c\u1015\u103c\u1004\u103a\u1014\u103e\u1004\u1037\u103a \u1000\u103d\u1014\u103a\u1015\u103b\u1030\u1010\u102c\u1021\u101e\u1036\u1010\u102d\u102f\u1037\u1000\u102d\u102f \u1010\u1005\u103a\u1001\u102f\u1001\u103b\u1004\u103a\u1038 \u1016\u103d\u1004\u1037\u103a\u1019\u1001\u103b\u1004\u103a\u1038 \u1015\u102d\u1010\u103a\u1011\u102c\u1038\u1019\u100a\u103a\u104b\n\nk195 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\n\nk196 = \u1024\u1021\u1006\u1004\u1037\u103a\u1010\u103d\u1004\u103a \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u100a\u1037\u103a\u1021\u101b\u102c\u1019\u103b\u102c\u1038\n\nk197 = \u1002\u103b\u102c\u1014\u101a\u103a\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\n\nk198 = \u1024\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u101e\u100a\u103a \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1021\u1001\u103c\u102c\u1038\u1002\u103b\u102c\u1014\u101a\u103a\u1014\u103e\u1004\u1037\u103a \u1011\u1015\u103a\u1014\u1031\u101e\u100a\u103a\u104b \u1021\u1001\u103c\u102c\u1038\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032 \u101b\u103d\u1031\u1038\u1015\u102b\u104b\n\nk199 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101e\u1019\u103b\u103e \u1024 PC \u1015\u1031\u102b\u103a\u101b\u103e\u102d \u1024\u1016\u102d\u102f\u1004\u103a\u1010\u103d\u1032\u1011\u1032\u1010\u103d\u1004\u103a\u101e\u102c \u101b\u103e\u102d\u1014\u1031\u1019\u100a\u103a\u104b\n\nk200 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101b\u102c \u1014\u1031\u101b\u102c\n\nk201 = { $path } \u1011\u1032\u101b\u103e\u102d \u1002\u103b\u102c\u1014\u101a\u103a\u101e\u102d\u102f\u1037 \u1015\u103c\u1014\u103a\u101e\u103d\u102c\u1038\n\nk202 = \u101e\u1004\u1037\u103a\u1002\u103b\u102c\u1014\u101a\u103a\n\nk203 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a \u101b\u103e\u102d\u1015\u103c\u102e\u1038 \u1011\u100a\u1037\u103a\u101e\u1019\u103b\u103e\u1000\u102d\u102f \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101e\u100a\u103a\u104b\n\nk204 = \u1019\u1031\u102c\u103a\u1012\u101a\u103a\u1011\u1036 \u1015\u102d\u102f\u1037\u101e\u100a\u1037\u103a \u1010\u1031\u102c\u1004\u103a\u1038\u1006\u102d\u102f\u1001\u103b\u1000\u103a\u1019\u103b\u102c\u1038 \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101b\u103e\u102d\u1014\u1031\u1019\u100a\u103a\u104b \"\u1006\u1000\u103a\u101c\u102f\u1015\u103a\" \u1000\u102d\u102f \u1014\u103e\u102d\u1015\u103a\u101c\u103b\u103e\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u104b\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a\n\nk209 = \u1021\u101b\u1014\u103a\u1019\u102d\u1010\u1039\u1010\u1030\u1019\u103e \u1015\u103c\u1014\u103a\u101a\u1030\n\nk210 = \u1024 PC \u1011\u1032 \u101c\u1000\u103a\u1019\u103e\u1010\u103a\u1011\u102d\u102f\u1038\u101d\u1004\u103a\u1015\u103c\u102e\u1038\u1014\u1031\u102c\u1000\u103a \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1005\u1010\u1004\u103a\u1019\u100a\u103a\u104b\n\nk211 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1005\u1010\u1004\u103a\n\nk212 = \u1021\u1006\u1004\u1037\u103a 8 \u1006\u1004\u1037\u103a\u1021\u1014\u1000\u103a { $n }\n\nk213 = \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1019\u103e\u102f \u1019\u1015\u103c\u102e\u1038\u1019\u102e \u101b\u1015\u103a\u101e\u103d\u102c\u1038\u101e\u100a\u103a\u104b\n\nk214 = \u1010\u1005\u103a\u1019\u102d\u1014\u1005\u103a\u1001\u1014\u1037\u103a \u1000\u103c\u102c\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk215 = \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1021\u101b\u102c \u101b\u103d\u1031\u1038\u101e\u100a\u103a\u1016\u103c\u1005\u103a\u1005\u1031 \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1024 PC \u1015\u1031\u102b\u103a\u1010\u103d\u1004\u103a\u101e\u102c \u101b\u103e\u102d\u1014\u1031\u1019\u100a\u103a\u104b \u1024\u101b\u103d\u1031\u1038\u1001\u103b\u101a\u103a\u1019\u103e\u102f\u1000 \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1019\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1000\u102d\u102f\u101e\u102c \u101e\u1010\u103a\u1019\u103e\u1010\u103a\u101e\u100a\u103a\u104b\n\nk216 = \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f\n\nk217 = \u1002\u103b\u102c\u1014\u101a\u103a \u101e\u102d\u1019\u103a\u1038\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1000\u103c\u1031\u102c\u1004\u103a\u1038\u1021\u101b\u102c\u1000\u102d\u102f \u1014\u102c\u1038\u101c\u100a\u103a\u1021\u1031\u102c\u1004\u103a \u1000\u1030\u100a\u102e\u1015\u1031\u1038\u101e\u100a\u103a\u104b \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u1019\u100a\u103a\u1000\u102d\u102f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1005\u1009\u103a \u101e\u102d\u102f\u1037\u1019\u101f\u102f\u1010\u103a \u1014\u1031\u102c\u1000\u103a\u1019\u103e \u101b\u103d\u1031\u1038\u1014\u102d\u102f\u1004\u103a\u101e\u100a\u103a\u104b\n\nk218 = \u1005\u1009\u103a\u1038\u1005\u102c\u1038\u1019\u103e\u102f\u1000\u102d\u102f \u1019\u100a\u103a\u101e\u100a\u1037\u103a\u1014\u1031\u101b\u102c\u1010\u103d\u1004\u103a \u101c\u102f\u1015\u103a\u1006\u1031\u102c\u1004\u103a\u101e\u1014\u100a\u103a\u1038\u104b\n\nk219 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1000\u1014\u1026\u1038 \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk220 = File Explorer \u1010\u103d\u1004\u103a \u1015\u103c\n\nk221 = \u1005\u1014\u1005\u103a\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = \u1005\u1010\u1004\u103a\n\nk228 = \u101c\u1000\u103a\u1019\u103e\u1010\u103a\u1011\u102d\u102f\u1038\u101d\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\n\nk229 = \u1005\u1010\u1004\u103a\u1019\u103e\u102f\n\nk230 = \u1002\u103b\u102c\u1014\u101a\u103a \u1021\u1001\u103c\u1031\u1021\u1014\u1031\u1000\u102d\u102f \u1016\u1010\u103a\u1019\u101b\u1015\u102b\n\nk231 = \u1019\u1031\u102c\u103a\u1012\u101a\u103a\u1000\u102d\u102f \u1005\u102e\u1005\u1009\u103a\u101e\u1010\u103a\u1019\u103e\u1010\u103a\u1014\u1031\u101e\u100a\u103a\n\nk232 = \u1024 PC \u1000\u102d\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u1014\u1031\u101e\u100a\u103a\n\nk233 = \u1019\u1031\u102c\u103a\u1012\u101a\u103a\u1019\u103b\u102c\u1038\u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1014\u1031\u101e\u100a\u103a\n\nk234 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1015\u103c\u1004\u103a\u1006\u1004\u103a\u1014\u1031\u101e\u100a\u103a\n\nk235 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000\u102d\u102f \u1005\u1010\u1004\u103a\u1014\u1031\u101e\u100a\u103a\n\nk236 = \u101b\u1015\u103a\n\nk237 = journal\n\nk238 = \u1011\u1015\u103a\u1005\u1019\u103a\u1038\u1015\u102b\n\nk239 = \u1019\u101e\u102d\u101b\u101e\u1031\u1038\u1015\u102b\n\nk240 = \u1021\u1019\u100a\u103a\u1019\u101b\u103e\u102d\u101e\u100a\u1037\u103a \u1005\u1000\u103a\n\nk241 = couldn't complete that update action. try again.\n\nk242 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1005\u1005\u103a\u1006\u1031\u1038\n\nk243 = \u1014\u1031\u102c\u1000\u103a\u1001\u1036\u1010\u103d\u1004\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038 \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk244 = \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038\n\nk245 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1001\u103b\u102d\u1014\u103a\u1010\u103d\u1004\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000 \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1010\u103d\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1019\u100a\u103a\u104b\n\nk246 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $target } \u101b\u101b\u103e\u102d\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u1015\u103c\u102e\n\nk247 = \u1015\u103c\u1014\u103a\u1005\u1005\u103a\n\nk248 = \u101a\u1001\u102f \u1005\u1005\u103a\u1006\u1031\u1038\u1015\u102b\n\nk249 = \u1005\u1005\u103a\u1006\u1031\u1038\u1014\u1031\u101e\u100a\u103a\u2026\n\nk250 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1015\u103c\u102e\u104b \u1015\u102d\u102f\u101e\u1005\u103a\u101e\u100a\u1037\u103a \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 \u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1005\u1005\u103a\u1006\u1031\u1038\u1014\u1031\u101e\u100a\u103a\u2026\n\nk251 = \u1014\u1031\u1037\u1010\u102d\u102f\u1004\u103a\u1038\n\nk252 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1010\u103d\u1004\u103a \u1012\u1031\u1010\u102c\u101e\u102f\u1036\u1038\u1005\u103d\u1032\u1019\u103e\u102f \u1010\u102d\u102f\u1004\u103a\u1038\u1010\u102c\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk253 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1010\u103d\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u101b\u1014\u103a \u1001\u103d\u1004\u1037\u103a\u1019\u1015\u103c\u102f\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk254 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 roaming \u101e\u102f\u1036\u1038\u1014\u1031\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk255 = \u1024\u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1000 \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1010\u103d\u1004\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u101b\u1014\u103a \u1001\u103d\u1004\u1037\u103a\u1015\u103c\u102f\u1019\u1015\u103c\u102f \u1019\u101e\u102d\u101e\u1016\u103c\u1004\u1037\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1005\u1010\u1004\u103a\u101e\u1031\u1038\u1015\u102b\u104b\n\nk256 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk257 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1021\u101e\u1005\u103a \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u1019\u1015\u103c\u102e\u1038\u1019\u1001\u103b\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u1006\u1032 \u1016\u103c\u1005\u103a\u1019\u100a\u103a\u104b\n\nk258 = { $target } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1014\u1031\u101e\u100a\u103a\n\nk259 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u103e\u102f\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u1019\u101e\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u104b\n\nk260 = \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u103e\u102f\u1000\u102d\u102f \u1021\u1015\u103c\u102e\u1038\u1019\u101e\u1010\u103a\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u104b \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1014\u1031\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk261 = \u1005\u1005\u103a\u1006\u1031\u1038\u1019\u103e\u102f \u1019\u1021\u1031\u102c\u1004\u103a\u1019\u103c\u1004\u103a\u1015\u102b\n\nk262 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1015\u103c\u102e\u1038\u1015\u102b\u104b\n\nk263 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1015\u103c\u102e\u1038\u1015\u102b\u104b \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u1006\u1032 \u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk264 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a \u1019\u1021\u1031\u102c\u1004\u103a\u1019\u103c\u1004\u103a\u1015\u102b\n\nk265 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1014\u1031\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a \u1014\u1031\u102c\u1000\u103a\u1010\u1005\u103a\u1000\u103c\u102d\u1019\u103a \u1005\u1010\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1019\u100a\u103a\u104b\n\nk266 = \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1019\u101b\u103e\u102d\u1010\u1031\u102c\u1037\u1015\u102b\u104b \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1015\u103c\u1014\u103a\u1005\u1005\u103a\u1015\u102b\u104b\n\nk267 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1019\u1015\u103c\u102e\u1038\u1015\u102b\n\nk268 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1005\u1010\u1004\u103a\u1019\u101b\u1015\u102b\u104b \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1011\u102c\u1038\u101e\u100a\u1037\u103a \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u101b\u103e\u102d\u1014\u1031\u1006\u1032\u1016\u103c\u1005\u103a\u101e\u100a\u103a\u104b\n\nk269 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1019\u1005\u1010\u1004\u103a\u1001\u1032\u1037\u1015\u102b\n\nk270 = journal { $version }\n\nk271 = \u1019\u100a\u103a\u1019\u103b\u103e\u1019\u1000\u103c\u102c\u1001\u100f\n\nk272 = \u101a\u1001\u102f \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\n\nk273 = \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a\u1000 \u1021\u1015\u103a\u1012\u102d\u1010\u103a \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1014\u1031\u101e\u100a\u103a\u104b\n\nk274 = { $downloaded } \u1000\u102d\u102f \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1014\u1031\u101e\u100a\u103a\n\nk275 = \u1001\u102f\u1014\u1000\n\nk276 = \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038 \u1005\u1005\u103a\u1006\u1031\u1038\u1001\u103b\u102d\u1014\u103a { $relative }\n\nk277 = \u101c\u1010\u102d\u102f\u1004\u103a\u1038\n\nk278 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1010\u1005\u103a\u1001\u102b\u1019\u103b\u103e \u1019\u1005\u1005\u103a\u1006\u1031\u1038\u1016\u1030\u1038\u1015\u102b\n\nk279 = \u1021\u101e\u102f\u1036\u1038\u1015\u103c\u102f\u1019\u103e\u102f\u1021\u1001\u103b\u1000\u103a\u1021\u101c\u1000\u103a\u1000\u102d\u102f \u1019\u1015\u102d\u102f\u1037\u1015\u102b\u104b \u1005\u1005\u103a\u1006\u1031\u1038\u101e\u100a\u1037\u103a\u1021\u1001\u102b \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1005\u102c\u101b\u1004\u103a\u1038\u1000\u102d\u102f \u101b\u101a\u1030\u101e\u100a\u103a\u104b \u1000\u1014\u1037\u103a\u101e\u1010\u103a\u1001\u103b\u1000\u103a\u1019\u101b\u103e\u102d\u101e\u100a\u1037\u103a \u1001\u103b\u102d\u1010\u103a\u1006\u1000\u103a\u1019\u103e\u102f\u1010\u103d\u1004\u103a\u101e\u102c \u1014\u1031\u102c\u1000\u103a\u1000\u103d\u101a\u103a\u1019\u103e \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u101e\u100a\u103a\u104b\n\nk280 = \u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 { $downloaded } \u1000\u102d\u102f \u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\u1015\u103c\u102e\u1038\u1015\u102b\u1015\u103c\u102e\u104b \u1002\u103b\u102c\u1014\u101a\u103a\u1021\u1000\u103a\u1015\u103a \u1014\u1031\u102c\u1000\u103a\u1010\u1005\u103a\u1000\u103c\u102d\u1019\u103a \u1005\u1010\u1004\u103a\u1001\u103b\u102d\u1014\u103a \u1002\u103b\u102c\u1014\u101a\u103a\u1000 \u1011\u100a\u1037\u103a\u101e\u103d\u1004\u103a\u1038\u1019\u100a\u103a\u104b\n\nk281 = \u1015\u103c\u1014\u103a\u1005\u1005\u103a\u101b\u1014\u103a \u1011\u1015\u103a\u1005\u1019\u103a\u1038\n\nk282 = \u1015\u103c\u1014\u103a\u1012\u1031\u102b\u1004\u103a\u1038\u101c\u102f\u1012\u103a\u101c\u102f\u1015\u103a\n\nk283 = \u1024\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038\u1000 \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u101b\u103e\u102d\u1019\u101b\u103e\u102d \u1021\u101c\u102d\u102f\u1021\u101c\u103b\u1031\u102c\u1000\u103a \u1019\u1005\u1005\u103a\u1006\u1031\u1038\u1014\u102d\u102f\u1004\u103a\u1015\u102b\u104b\n\nk284 = \u1021\u1015\u103a\u1012\u102d\u1010\u103a\u1019\u103b\u102c\u1038 \u1019\u101b\u1014\u102d\u102f\u1004\u103a\u1015\u102b\n\nk285 = \u1002\u103b\u102c\u1014\u101a\u103a\u101e\u100a\u103a \u1014\u1031\u102c\u1000\u103a\u1006\u102f\u1036\u1038\u1017\u102c\u1038\u101b\u103e\u1004\u103a\u1038 \u1016\u103c\u1005\u103a\u101e\u100a\u103a\n\nk286 = \u1021\u1015\u1010\u103a\u1010\u102d\u102f\u1004\u103a\u1038\n\nk287 = \u1016\u103c\u1005\u103a\u1001\u1032\u1037\u101e\u100a\u1037\u103a\u1021\u101b\u102c\n\nk288 = \u101e\u1004\u1037\u103a\u1005\u1000\u103a\u1019\u103b\u102c\u1038\n\n",
"hi": "k0 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u090f\u0901\n\nk1 = \u091f\u0930\u094d\u092e\u093f\u0928\u0932 \u0916\u094b\u0932\u0947\u0902\n\nk2 = \u0915\u0941\u091b \u092d\u0940 \u0905\u092a\u0928\u0940 \u091c\u0917\u0939 \u0938\u0947 \u0928\u0939\u0940\u0902 \u0939\u091f\u093e\u0964 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0939\u092e\u0947\u0936\u093e \u092f\u0939\u0940\u0902 \u0925\u093e\u0964\n\nk3 = \u092c\u0948\u0915\u0905\u092a \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0938\u0941\u0930\u0915\u094d\u0937\u093f\u0924 \u0930\u0916\u0924\u093e \u0939\u0948\u0964 \u0907\u0938\u0947 \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u0938\u0947\u091f \u0905\u092a \u0915\u0930\u0947\u0902\u0964\n\nk4 = \u092c\u0948\u0915\u0905\u092a\n\nk5 = solstone\n\nk6 = \u0906\u092a\u0915\u093e \u092c\u094d\u0930\u093e\u0909\u091c\u093c\u0930 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932\u093e\u0964\n\nk7 = \u0906\u092a\u0915\u0947 \u092a\u0942\u0930\u093e \u0915\u0930\u0924\u0947 \u0939\u0940 \u092f\u0939 \u0935\u093f\u0902\u0921\u094b \u0906\u0917\u0947 \u092c\u0922\u093c\u0947\u0917\u0940\u0964\n\nk8 = \u092c\u094d\u0930\u093e\u0909\u091c\u093c\u0930 \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0915\u0930\u0947\u0902\n\nk9 = \u0930\u0926\u094d\u0926 \u0915\u0930\u0947\u0902\n\nk10 = \u091a\u0941\u0928\u0947\u0902\n\nk11 = \u092c\u0902\u0926 \u0915\u0930\u0947\u0902\n\nk12 = \u092f\u0939 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0939\u0948\n\nk13 = \u091c\u093e\u0930\u0940 \u0930\u0916\u0947\u0902\n\nk14 = solstone \u0910\u092a \u092e\u0947\u0902 \u091c\u093e\u0930\u0940 \u0930\u0916\u0947\u0902\n\nk15 = \u0915\u0949\u092a\u0940 \u0939\u094b \u0917\u092f\u093e \u2713\n\nk16 = \u0915\u0949\u092a\u0940 \u0939\u094b \u0917\u092f\u093e\n\nk17 = \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902\n\nk18 = \u0915\u0949\u092a\u0940 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u0940\u0964 \u091f\u0947\u0915\u094d\u0938\u094d\u091f \u091a\u0941\u0928\u0947\u0902 \u0914\u0930 \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902\u0964\n\nk19 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0932\u093f\u0902\u0915 \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902\n\nk20 = { $time } \u092e\u0947\u0902 \u0938\u092e\u092f \u0938\u0940\u092e\u093e \u092a\u0942\u0930\u0940 \u0939\u094b\u0917\u0940\n\nk21 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u090f\u0901 \u0914\u0930 \u0935\u0939 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u091c\u0941\u0921\u093c \u091c\u093e\u090f\u0917\u093e\u0964\n\nk22 = \u0905\u092d\u0940 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0928\u0939\u0940\u0902\n\nk23 = \u0906\u092a\u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0932\u094b\u0921 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u0947\n\nk24 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u0947 \u0939\u0948\u0902\u2026\n\nk25 = \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk26 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u0932 \u0928\u0939\u0940\u0902 \u0930\u0939\u093e \u0939\u0948\n\nk27 = \u0926\u0942\u0938\u0930\u093e \u091c\u0930\u094d\u0928\u0932\n\nk28 = \u0921\u093f\u0935\u093e\u0907\u0938\n\nk29 = \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0939\u0941\u0908 \u0921\u093f\u0938\u094d\u0915 \u091c\u0917\u0939\n\nk30 = \u091a\u0932 \u0928\u0939\u0940\u0902 \u0930\u0939\u093e \u0939\u0948\n\nk31 = \u091a\u0932 \u0928\u0939\u0940\u0902 \u0930\u0939\u093e \u0939\u0948\n\nk32 = \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\n\nk33 = \u0936\u0941\u0930\u0942 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk34 = \u092c\u0902\u0926 \u0939\u0948\n\nk35 = \u092c\u0902\u0926 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk36 = Windows \u0915\u0947 \u0932\u093f\u090f solstone \u0910\u092a \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk37 = { $total } \u092e\u0947\u0902 \u0938\u0947 { $done }\n\nk38 = task_installed \u092c\u0942\u0932\u093f\u092f\u0928 \u0939\u094b\u0928\u093e \u091a\u093e\u0939\u093f\u090f\n\nk39 = \u091c\u0930\u094d\u0928\u0932 \u0928\u0947 \u0935\u091c\u0939 \u0928\u0939\u0940\u0902 \u092c\u0924\u093e\u0908\n\nk40 = { \"solstone journal\" } \u0928\u0939\u0940\u0902 \u091a\u0932 \u0938\u0915\u093e: { $error }\n\nk41 = \u092f\u0939 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0938\u094d\u0915\u094d\u0930\u0940\u0928 \u092a\u0930 \u0926\u093f\u0916 \u0930\u0939\u093e \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk42 = \u092b\u093c\u094d\u0932\u094b \u0915\u093e \u0905\u091c\u094d\u091e\u093e\u0924 \u0909\u0926\u094d\u0926\u0947\u0936\u094d\u092f { $intent }\n\nk43 = \u0935\u0939 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u0935\u0939\u093e\u0901 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk44 = \u091a\u0941\u0928\u0947\u0902 \u0915\u093f \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0915\u0939\u093e\u0901 \u0930\u0939\u0947\u0917\u093e\n\nk45 = solstone \u0910\u092a \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0939\u0932\u0947 \u0939\u0940 \u0936\u0941\u0930\u0942 \u0939\u094b \u091a\u0941\u0915\u093e \u0939\u0948\u0964 \u0907\u0938\u0947 \u092a\u0942\u0930\u093e \u0915\u0930\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0909\u0938\u0947 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk46 = \u0910\u092a \u0938\u0947\u091f\u0905\u092a \u091b\u094b\u0921\u093c\u093e \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u093e\u0964 \u0938\u0947\u091f\u0905\u092a \u091c\u093e\u0901\u091a\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u092c\u0902\u0926 \u0915\u0930\u0915\u0947 \u092b\u093f\u0930 \u0938\u0947 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk47 = solstone \u0910\u092a \u092e\u0947\u0902 \u0906\u0917\u0947 \u0928\u0939\u0940\u0902 \u092c\u0922\u093c \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk48 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u0924\u0938\u094d\u0935\u0940\u0930 \u092c\u093e\u0907\u091f \u0915\u0947 \u0930\u0942\u092a \u092e\u0947\u0902 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk49 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u092c\u0939\u0941\u0924 \u091c\u093c\u094d\u092f\u093e\u0926\u093e \u0924\u0938\u094d\u0935\u0940\u0930\u0947\u0902 \u0939\u0948\u0902\n\nk50 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u0915\u094b\u0908 \u0924\u0938\u094d\u0935\u0940\u0930 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk51 = \u0906\u0907\u0915\u0928 \u0915\u0940 \u0924\u0938\u094d\u0935\u0940\u0930 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk52 = \u0906\u0907\u0915\u0928 \u0915\u093e \u0906\u0915\u093e\u0930 \u0928\u0939\u0940\u0902 \u0926\u093f\u092f\u093e \u0917\u092f\u093e \u0939\u0948\n\nk53 = { $side } px \u0915\u0940 \u0906\u0907\u0915\u0928 \u0924\u0938\u094d\u0935\u0940\u0930 { $side } px \u0915\u093e PNG \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk54 = \u0906\u0907\u0915\u0928 \u0915\u093e \u0905\u0928\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u0906\u0915\u093e\u0930 { $side }\n\nk55 = \u0935\u0939 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092a\u0924\u093e \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk56 = \u091c\u0930\u094d\u0928\u0932 \u091c\u0935\u093e\u092c \u0928\u0939\u0940\u0902 \u0926\u0947 \u0930\u0939\u093e \u0939\u0948\n\nk57 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0928\u0947 { $status } \u091c\u0935\u093e\u092c \u0926\u093f\u092f\u093e\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = \u092f\u0939 \u0928\u093f\u0936\u093e\u0928 \u0938\u094d\u0915\u094d\u0930\u0940\u0928 \u092a\u0930 \u0926\u093f\u0916 \u0930\u0939\u0947 \u0928\u093f\u0936\u093e\u0928 \u0938\u0947 \u092e\u0947\u0932 \u0928\u0939\u0940\u0902 \u0916\u093e\u0924\u093e\n\nk60 = \u0915\u094b\u0908 \u0914\u0930 \u0915\u093e\u092e \u092a\u0939\u0932\u0947 \u0938\u0947 \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\u0964 \u0907\u0938\u0915\u0947 \u0916\u0924\u094d\u092e \u0939\u094b\u0928\u0947 \u0915\u093e \u0907\u0902\u0924\u091c\u093c\u093e\u0930 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk61 = \u0910\u092a \u0935\u0939 \u092a\u0947\u091c \u0928\u0939\u0940\u0902 \u0916\u094b\u0932\u0924\u093e\n\nk62 = \u0935\u0939 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0932\u093f\u0902\u0915 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk63 = on \u092a\u0948\u0930\u093e\u092e\u0940\u091f\u0930 \u0928\u0939\u0940\u0902 \u092e\u093f\u0932\u093e\n\nk64 = \u0906\u092a\u0915\u0940 \u091c\u0930\u094d\u0928\u0932 \u0938\u0942\u091a\u0940 \u0938\u0939\u0947\u091c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\u0964 \u0910\u092a \u0915\u0940 \u0938\u0947\u091f\u093f\u0902\u0917 \u092b\u093c\u093e\u0907\u0932 \u091c\u093e\u0901\u091a\u0947\u0902 \u0914\u0930 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk65 = \u0930\u0940\u0921\u093e\u092f\u0930\u0947\u0915\u094d\u091f \u0915\u0940 \u0905\u0928\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u092e\u0902\u091c\u093c\u093f\u0932\n\nk66 = \u0905\u091c\u094d\u091e\u093e\u0924 \u0905\u0928\u0941\u0930\u094b\u0927 { $command }\n\nk67 = { $method } { $path } \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u0910\u0938\u093e \u0930\u0942\u091f \u0928\u0939\u0940\u0902 \u0939\u0948 \u091c\u093f\u0938\u0915\u093e \u0910\u092a \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0924\u093e \u0939\u094b\n\nk68 = \u0907\u0938 PC \u092a\u0930 Microsoft Edge WebView2 Runtime \u092e\u094c\u091c\u0942\u0926 \u0928\u0939\u0940\u0902 \u0939\u0948\u0964 Microsoft \u0938\u0947 WebView2 Runtime \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 \u091c\u0930\u094d\u0928\u0932 \u0926\u094b\u092c\u093e\u0930\u093e \u0916\u094b\u0932\u0947\u0902\u0964\n\nk69 = \u0907\u0938 \u092c\u093f\u0932\u094d\u0921 \u092e\u0947\u0902 \u0928\u0947\u091f\u093f\u0935 \u0938\u0947\u091f\u0905\u092a \u0915\u0940 \u0915\u093e\u0930\u094d\u0930\u0935\u093e\u0907\u092f\u093e\u0901 \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\u0902\n\nk70 = \u091c\u0930\u094d\u0928\u0932 \u092c\u0926\u0932\u0928\u0947 \u0938\u0947 \u092a\u0939\u0932\u0947 solstone \u0910\u092a \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0915\u0930\u0947\u0902\u0964\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = \u0938\u0947\u091f\u0905\u092a \u0915\u0949\u092a\u0940 \u0915\u093e JSON \u0905\u092e\u093e\u0928\u094d\u092f \u0939\u0948: { $error }\n\nk73 = \u0907\u0938 \u092c\u093f\u0932\u094d\u0921 \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u0915\u093e \u0915\u094d\u0930\u092e \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk74 = \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e: { $error }\n\nk75 = \u091c\u0930\u094d\u0928\u0932 \u0915\u0947 \u0938\u0947\u091f\u0905\u092a \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u092a\u0922\u093c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\n\nk76 = \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk77 = \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906: { $error }\n\nk78 = Windows { $target } \u0928\u0939\u0940\u0902 \u0916\u094b\u0932 \u0938\u0915\u093e\n\nk79 = couldn't open that folder.\n\nk80 = \u0938\u093e\u0907\u0928-\u0907\u0928 \u0938\u0942\u091a\u0940 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u0940 (Windows \u0915\u0940 \u0924\u094d\u0930\u0941\u091f\u093f { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = \u0938\u093e\u0907\u0928-\u0907\u0928 \u0938\u0942\u091a\u0940 \u0928\u0939\u0940\u0902 \u092c\u0926\u0932\u0940 \u091c\u093e \u0938\u0915\u0940 (Windows \u0915\u0940 \u0924\u094d\u0930\u0941\u091f\u093f { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = \u091c\u0930\u094d\u0928\u0932 \u0928\u0947 \u0915\u094b\u0908 \u0938\u094d\u0925\u093f\u0924\u093f \u0928\u0939\u0940\u0902 \u092c\u0924\u093e\u0908\n\nk85 = \u0938\u094d\u0925\u093f\u0924\u093f \u0915\u093e \u0905\u0928\u092a\u0947\u0915\u094d\u0937\u093f\u0924 \u0938\u094d\u0915\u0940\u092e\u093e { $schema }\n\nk86 = \u092f\u0939 \u091a\u0930\u0923 \u0938\u0939\u0947\u091c\u093e \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk87 = \u091f\u0930\u094d\u092e\u093f\u0928\u0932 \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u093e: { $error }\n\nk88 = \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u093e \u0935\u093f\u0915\u0932\u094d\u092a \u092e\u093e\u0932\u0942\u092e \u0928\u0939\u0940\u0902\n\nk89 = \u0907\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0938\u094d\u0925\u093e\u0928\u0940\u092f \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\n\nk90 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0905\u092a\u0928\u0940 \u0935\u093f\u0902\u0921\u094b \u0928\u0939\u0940\u0902 \u0916\u094b\u0932 \u0938\u0915\u093e\u0964{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = \u0938\u094d\u0925\u093f\u0924\u093f\n\nk93 = \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\n\nk94 = \u092f\u0939 \u0910\u092a \u0907\u0938 PC \u092a\u0930 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u093e\u0932\u0942 \u0930\u0916\u0924\u093e \u0939\u0948\u0964 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u092c\u094d\u0930\u093e\u0909\u091c\u093c\u0930 \u092e\u0947\u0902 \u0916\u0941\u0932\u0924\u093e \u0939\u0948\u0964\n\nk95 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u090f\u0915 \u0928\u091c\u093c\u0930 \u092e\u0947\u0902\n\nk96 = \u091c\u0930\u094d\u0928\u0932 \u092e\u093f\u0932\u093e\n\nk97 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 { $relative } \u0926\u093f\u0916\u093e\n\nk98 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0905\u092d\u0940 \u0926\u093f\u0916\u093e\n\nk99 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0905\u092d\u0940 \u0926\u093f\u0916\u093e \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk100 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 { $relative } \u0926\u093f\u0916\u093e \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk101 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0915\u092c \u0926\u093f\u0916\u093e, \u092a\u0924\u093e \u0928\u0939\u0940\u0902\n\nk102 = \u0906\u0916\u093f\u0930\u0940 \u092c\u093e\u0930 \u0915\u092c \u0926\u093f\u0916\u093e, \u092a\u0924\u093e \u0928\u0939\u0940\u0902 \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk103 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0928\u092f\u093e \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0935\u093e\u0932\u093e \u0932\u093f\u0902\u0915 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk104 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u0902\u0915 \u0915\u0940 \u0938\u092e\u092f \u0938\u0940\u092e\u093e \u092a\u0942\u0930\u0940 \u0939\u094b \u0917\u0908\n\nk105 = \u0938\u094d\u091f\u094b\u0930\u0947\u091c \u0915\u0940 \u091c\u0917\u0939\n\nk106 = \u091c\u0930\u094d\u0928\u0932 \u092c\u0926\u0932\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f, solstone \u0910\u092a \u092e\u0947\u0902 \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0915\u0930\u0947\u0902 \u092f\u093e \u0935\u0939 \u091a\u0930\u0923 \u091b\u094b\u0921\u093c\u0947\u0902\u0964 \u092c\u093e\u0926 \u092e\u0947\u0902 \"\u0921\u093f\u0935\u093e\u0907\u0938\" \u092e\u0947\u0902 \u0910\u092a \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0908 \u091c\u093e \u0938\u0915\u0924\u0940 \u0939\u0948\u0964\n\nk107 = \u0910\u092a \u0938\u0947\u091f\u0905\u092a \u091b\u094b\u0921\u093c\u0947\u0902\n\nk108 = \u0938\u0947\u091f\u0905\u092a \u0930\u0941\u0915 \u091c\u093e\u0924\u093e \u0939\u0948\u0964\n\nk109 = \u0935\u0939\u093e\u0901 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092c\u0948\u0915\u0905\u092a \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930\u0928\u0947 \u092a\u0930 \u0928\u092f\u093e \u091c\u0930\u094d\u0928\u0932 \u0935\u0939 \u092c\u0948\u0915\u0905\u092a \u0905\u092a\u0928\u0947 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u092e\u0947\u0902 \u0932\u0947 \u0932\u0947\u0917\u093e\u0964 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092c\u0948\u0915\u0905\u092a \u0924\u092c \u0924\u0915 \u0930\u0941\u0915 \u091c\u093e\u090f\u0917\u093e, \u091c\u092c \u0924\u0915 \u0906\u092a \u0907\u0938\u0947 \u092b\u093f\u0930 \u091a\u093e\u0932\u0942 \u0928\u0939\u0940\u0902 \u0915\u0930\u0924\u0947\u0964\n\nk110 = \u0907\u0938 PC \u092a\u0930 \u0926\u0942\u0938\u0930\u0947 \u091c\u0930\u094d\u0928\u0932\n\nk111 = \u0926\u094b\u0928\u094b\u0902 \u0915\u093e \u0928\u093f\u0936\u093e\u0928 \u090f\u0915 \u0939\u0940 \u0939\u0948, \u0907\u0938\u0932\u093f\u090f \u0906\u092a\u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0909\u0938 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a\u0947\u0902\u0917\u0947 \u091c\u094b \u091a\u0932 \u0930\u0939\u093e \u0939\u094b\u0917\u093e\u0964\n\nk112 = { $path } \u0935\u093e\u0932\u093e \u091c\u0930\u094d\u0928\u0932 \u092d\u0940 sol pbc \u0915\u0947 \u0938\u0902\u091a\u093e\u0932\u0928 \u092e\u0947\u0902 \u091a\u0932 \u0930\u0939\u0947 \u0907\u0938 \u090f\u0928\u094d\u0915\u094d\u0930\u093f\u092a\u094d\u091f\u0947\u0921 \u092c\u0948\u0915\u0905\u092a \u0915\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0924\u093e \u0939\u0948\u0964 \u0926\u094b\u0928\u094b\u0902 \u092e\u0947\u0902 \u0938\u0947 \u090f\u0915 \u0939\u0940 \u0907\u0938\u0915\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930 \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0905\u0917\u0930 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092c\u0948\u0915\u0905\u092a \u0930\u0941\u0915 \u091c\u093e\u090f, \u0924\u094b \u092c\u0948\u0915\u0905\u092a \u092e\u0947\u0902 \u0907\u0938\u0947 \u092b\u093f\u0930 \u091a\u093e\u0932\u0942 \u0915\u0930\u0947\u0902\u0964\n\nk113 = \u0928\u092f\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk114 = { $path } \u092e\u0947\u0902 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u090f\u0917\u093e \u0914\u0930 \u092c\u093f\u0928\u093e \u0915\u093f\u0938\u0940 \u092c\u0926\u0932\u093e\u0935 \u0915\u0947 \u0935\u0939\u0940\u0902 \u0930\u0939\u0947\u0917\u093e\u0964 \u0907\u0938\u0915\u0947 \u092c\u093e\u0926 \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0917\u093e, \u091c\u0939\u093e\u0901 \u0906\u092a \u092c\u0948\u0915\u0905\u092a \u0938\u0947 \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk115 = \u0928\u092f\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902?\n\nk116 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u090f\u0917\u093e \u0914\u0930 \u092c\u093f\u0928\u093e \u0915\u093f\u0938\u0940 \u092c\u0926\u0932\u093e\u0935 \u0915\u0947 \u0905\u092a\u0928\u0947 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u092e\u0947\u0902 \u0930\u0939\u0947\u0917\u093e\u0964 \u0938\u0947\u091f\u0905\u092a \u092e\u0947\u0902 \u0906\u092a \u092c\u0948\u0915\u0905\u092a \u0938\u0947 \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902 \u0914\u0930 \u092f\u0939\u093e\u0901 \u0938\u0947 \u0907\u0938 \u091c\u0930\u094d\u0928\u0932 \u092a\u0930 \u0932\u094c\u091f \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk117 = \u092c\u0926\u0932\u0947\u0902\n\nk118 = { $path } \u092e\u0947\u0902 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u090f\u0917\u093e \u0914\u0930 \u092c\u093f\u0928\u093e \u0915\u093f\u0938\u0940 \u092c\u0926\u0932\u093e\u0935 \u0915\u0947 \u0935\u0939\u0940\u0902 \u0930\u0939\u0947\u0917\u093e\u0964 \u092f\u0939\u093e\u0901 \u0938\u0947 \u0906\u092a \u0909\u0938 \u092a\u0930 \u0932\u094c\u091f \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk119 = { $path } \u0935\u093e\u0932\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0947\u0902?\n\nk120 = \u092f\u0939 \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930\u0947\u0902\n\nk121 = \u0906\u0907\u090f, \u0907\u0938 PC \u092a\u0930 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0928\u093e\u090f\u0901\n\nk122 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u0938\u093e\u092b\u093c \u0915\u0930\u0947\u0902\n\nk123 = \u0906\u092a\u0915\u0940 \u092f\u093e\u0926\u0947\u0902 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u0930\u0939\u0924\u0940 \u0939\u0948\u0902\u0964 \u0939\u0930 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 \u092c\u093f\u0928\u093e PIN \u0915\u0947 \u0916\u0941\u0932\u0947\u0917\u093e\u0964\n\nk124 = PIN \u0938\u093e\u092b\u093c \u0915\u0930\u0947\u0902\n\nk125 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u0938\u093e\u092b\u093c \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk126 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u092c\u0902\u0926 \u0939\u0948\u0964\n\nk127 = \u0921\u0948\u0936\u092c\u094b\u0930\u094d\u0921 PIN \u0938\u093e\u092b\u093c \u0915\u0930\u0947\u0902?\n\nk128 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932, \u0938\u0947\u091f\u0905\u092a \u0905\u092d\u0940 \u092c\u093e\u0915\u0940 \u0939\u0948\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = \u0906\u092a\u0915\u093e\u00b7\u091c\u0930\u094d\u0928\u0932\n\nk131 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u0928\u093f\u0936\u093e\u0928, \u0905\u092d\u0940 \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902\n\nk132 = \u0928\u093f\u0936\u093e\u0928\u00b7\u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902\n\nk133 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk134 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0920\u0940\u0915 \u0915\u0930\u0947\u0902 \u092f\u093e \u092b\u093f\u0930 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0902\u0964 \u092b\u093f\u0930 \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0926\u094b\u092c\u093e\u0930\u093e \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\u0964\n\nk135 = \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0915\u0930\u0947\u0902? \u0905\u092d\u0940 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u091c\u093c\u0930\u093f\u090f \u091c\u0941\u0921\u093c\u0947 \u0938\u092d\u0940 \u0921\u093f\u0935\u093e\u0907\u0938 \u0921\u093f\u0938\u094d\u0915\u0928\u0947\u0915\u094d\u091f \u0939\u094b \u091c\u093e\u090f\u0901\u0917\u0947\u0964\n\nk136 = \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u092c\u0902\u0926 \u0915\u0930\u0947\u0902\n\nk137 = \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u092c\u0902\u0926\n\nk138 = \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0905\u092c \u092d\u0940 \u092f\u0939\u0940\u0902 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u0926\u0942\u0938\u0930\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u091c\u093c\u0930\u093f\u090f \u092b\u093c\u094b\u0928 \u092f\u093e \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0909\u0938\u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902\u0964\n\nk139 = \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0905\u092c \u092d\u0940 \u092f\u0939\u0940\u0902 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u0926\u0942\u0938\u0930\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u091c\u093c\u0930\u093f\u090f \u092b\u093c\u094b\u0928 \u092f\u093e \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0909\u0938\u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902\u0964 \u0907\u0938\u0915\u0947 \u092c\u093e\u0926 Windows \u092a\u0942\u091b \u0938\u0915\u0924\u093e \u0939\u0948 \u0915\u093f \u091c\u0930\u094d\u0928\u0932 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u0930 \u0938\u0915\u0924\u093e \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902\u0964 \u0938\u093e\u092e\u093e\u0928\u094d\u092f \u0916\u093e\u0924\u0947 \u092a\u0930 \u090f\u0921\u092e\u093f\u0928 \u0915\u094b \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947\u0928\u0940 \u0939\u094b\u0917\u0940\u0964\n\nk140 = \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0916\u0941\u0932\u093e \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902, \u092f\u0939 \u0938\u0947\u091f\u093f\u0902\u0917 \u092c\u0926\u0932\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\u0964\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u0947\u0964\n\nk143 = \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e\n\nk144 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964\n\nk145 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964 \u0905\u0917\u0930 Windows \u0928\u0947 \u0928\u0939\u0940\u0902 \u092a\u0942\u091b\u093e \u0914\u0930 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092c \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u092a\u093e \u0930\u0939\u093e, \u0924\u094b Windows \u092e\u0947\u0902 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0915\u094b\u0908 \u092a\u093f\u091b\u0932\u093e \u091a\u0941\u0928\u093e\u0935 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0930\u094b\u0915 \u0930\u0939\u093e \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u090f\u0921\u092e\u093f\u0928 Windows Security \u092e\u0947\u0902 Firewall & network protection \u203a Allow an app through firewall \u092e\u0947\u0902 \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk146 = \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902\n\nk147 = \u0909\u0938\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u092e\u094c\u091c\u0942\u0926 \u0921\u093f\u0935\u093e\u0907\u0938 \u0938\u0940\u0927\u0947 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk148 = \u090f\u0915 \u0939\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u0947 \u0938\u093e\u0925 \u0938\u0940\u0927\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964 \u0905\u0917\u0930 Windows \u0928\u0947 \u0928\u0939\u0940\u0902 \u092a\u0942\u091b\u093e \u0914\u0930 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092c \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u092a\u093e \u0930\u0939\u093e, \u0924\u094b Windows \u092e\u0947\u0902 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0915\u094b\u0908 \u092a\u093f\u091b\u0932\u093e \u091a\u0941\u0928\u093e\u0935 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0930\u094b\u0915 \u0930\u0939\u093e \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u090f\u0921\u092e\u093f\u0928 Windows Security \u092e\u0947\u0902 Firewall & network protection \u203a Allow an app through firewall \u092e\u0947\u0902 \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk149 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u090f\u091c\u0947\u0902\u091f \u0935\u093e\u0932\u0947 \u0939\u093f\u0938\u094d\u0938\u0947 \u092e\u0947\u0902 \u0907\u0938\u0947 \u092c\u0902\u0926 \u0915\u0930\u0928\u0947 \u092a\u0930 \u0909\u0928 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0940 \u092a\u0939\u0941\u0901\u091a \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u0924\u0940 \u0939\u0948\u0964\n\nk150 = \"\u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u092a\u0930 \u090f\u091c\u0947\u0902\u091f\" \u091a\u093e\u0932\u0942 \u0930\u0939\u0928\u0947 \u0924\u0915 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u0941\u0932\u093e \u0930\u0939\u0924\u093e \u0939\u0948\u0964 \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u090f\u091c\u0947\u0902\u091f \u0935\u093e\u0932\u0947 \u0939\u093f\u0938\u094d\u0938\u0947 \u092e\u0947\u0902 \u0907\u0938\u0947 \u092c\u0902\u0926 \u0915\u0930\u0928\u0947 \u092a\u0930 \u0909\u0928 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0940 \u092a\u0939\u0941\u0901\u091a \u092c\u0902\u0926 \u0939\u094b \u091c\u093e\u0924\u0940 \u0939\u0948\u0964 \u0905\u0917\u0930 Windows \u0928\u0947 \u0928\u0939\u0940\u0902 \u092a\u0942\u091b\u093e \u0914\u0930 \u0915\u094b\u0908 \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092c \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u092a\u093e \u0930\u0939\u093e, \u0924\u094b Windows \u092e\u0947\u0902 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0915\u094b\u0908 \u092a\u093f\u091b\u0932\u093e \u091a\u0941\u0928\u093e\u0935 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0930\u094b\u0915 \u0930\u0939\u093e \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u090f\u0921\u092e\u093f\u0928 Windows Security \u092e\u0947\u0902 Firewall & network protection \u203a Allow an app through firewall \u092e\u0947\u0902 \u0907\u0938\u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk151 = \u0915\u092d\u0940 \u0915\u0928\u0947\u0915\u094d\u091f \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk152 = \u0915\u092d\u0940 \u0915\u0928\u0947\u0915\u094d\u091f \u0928\u0939\u0940\u0902 \u0939\u0941\u0906 \u00b7 { $date } \u0915\u094b \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0940\n\nk153 = \u092c\u0948\u0915\u0905\u092a \u0916\u094b\u0932\u0947\u0902\n\nk154 = \u0938\u0947\u091f\u0905\u092a \u092a\u0947\u091c \u0916\u094b\u0932\u0947\u0902\n\nk155 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0928\u092f\u093e \u0932\u093f\u0902\u0915 \u0916\u094b\u0932\u0947\u0902\n\nk156 = \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0916\u094b\u0932\u0947\u0902\n\nk157 = \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u092a\u0930 \u090f\u0915 \u092c\u093e\u0930 \u092e\u0947\u0902 \u090f\u0915 \u0939\u0940 \u091c\u0930\u094d\u0928\u0932 \u091a\u0932\u0924\u093e \u0939\u0948\u0964 \u092f\u0939\u093e\u0901 \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0916\u093e\u0924\u0947 \u0915\u093e \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\u0964 \u0909\u0938 \u0916\u093e\u0924\u0947 \u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b\u0928\u0947 \u092f\u093e \u0909\u0938 \u0916\u093e\u0924\u0947 \u0938\u0947 \u0932\u0949\u0917 \u0911\u092b\u093c \u0915\u0930\u0928\u0947 \u0915\u0947 \u092c\u093e\u0926 \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0939\u094b \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk158 = \u0907\u0938 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u092a\u0930 \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u0916\u093e\u0924\u0947 \u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091a\u0932 \u0930\u0939\u093e \u0939\u0948\n\nk159 = \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u090f\u0901\n\nk160 = \u0939\u094b \u0917\u092f\u093e\n\nk161 = \"{ $label }\" \u0905\u092c \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e \u0939\u0948\n\nk162 = \u0905\u092c \u090f\u0915 \u0928\u092f\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e \u0939\u0948\n\nk163 = \u0909\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0926\u0947\u0916\u0947\u0902 \u0915\u093f \u092f\u0939\u0940 \u0928\u093f\u0936\u093e\u0928 \u0926\u093f\u0916 \u0930\u0939\u093e \u0939\u0948, \u092b\u093f\u0930 \u0935\u0939\u0940\u0902 \u091c\u0935\u093e\u092c \u0926\u0947\u0902\u0964 \u0915\u094d\u092f\u093e \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0906\u092a\u0928\u0947 \u0928\u0939\u0940\u0902 \u092c\u0928\u093e\u0908?\n\nk164 = \u0909\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u092a\u0930 \u0926\u0947\u0916\u0947\u0902 \u0915\u093f \u092f\u0939\u0940 \u0928\u093f\u0936\u093e\u0928 \u0926\u093f\u0916 \u0930\u0939\u093e \u0939\u0948, \u092b\u093f\u0930 \u0935\u0939\u0940\u0902 \u091c\u0935\u093e\u092c \u0926\u0947\u0902\u0964 \u0935\u0939 \u0915\u0939\u0940\u0902 \u0938\u0947 \u092d\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e \u0939\u0948\u0964 \u0915\u094d\u092f\u093e \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0906\u092a\u0928\u0947 \u0928\u0939\u0940\u0902 \u092c\u0928\u093e\u0908?\n\nk165 = \u0905\u0917\u0930 solstone \u0910\u092a \u092a\u0942\u091b\u0947, \u0924\u094b \u0926\u0947\u0916\u0947\u0902 \u0915\u093f \u092f\u0939\u0940 \u0928\u093f\u0936\u093e\u0928 \u0926\u093f\u0916 \u0930\u0939\u093e \u0939\u0948, \u092b\u093f\u0930 \u0935\u0939\u0940\u0902 \u091c\u0935\u093e\u092c \u0926\u0947\u0902\u0964 \u0915\u094d\u092f\u093e \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0906\u092a\u0928\u0947 \u0928\u0939\u0940\u0902 \u092c\u0928\u093e\u0908?\n\nk166 = \u0907\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0928\u0939\u0940\u0902 \u0939\u091f \u0938\u0915\u0940\u0964 \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902 \u092f\u093e \u0907\u0938\u0947 \u0921\u093f\u0935\u093e\u0907\u0938 \u0935\u093e\u0932\u0947 \u0939\u093f\u0938\u094d\u0938\u0947 \u0938\u0947 \u0939\u091f\u093e\u090f\u0901\u0964\n\nk167 = \u091c\u094b\u0921\u093c\u0940 \u0939\u091f \u0917\u0908\u0964 \u092b\u093f\u0930 \u0938\u0947 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u0928\u0947 \u0924\u0915 \u092f\u0939 \u0921\u093f\u0935\u093e\u0907\u0938 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e\u0964\n\nk168 = \u0907\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u0939\u091f\u093e\u090f\u0901\n\nk169 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0906\u092a\u0915\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u092c\u0902\u0926 \u0939\u0948\u0964 \u0907\u0938\u0932\u093f\u090f \u0915\u094b\u0908 \u0926\u0942\u0938\u0930\u093e \u0921\u093f\u0935\u093e\u0907\u0938 \u0905\u092d\u0940 \u0938\u0940\u0927\u0947 \u0909\u0938 \u0924\u0915 \u0928\u0939\u0940\u0902 \u092a\u0939\u0941\u0901\u091a \u0938\u0915\u0924\u093e\u0964 \u0905\u092a\u0928\u093e \u091c\u0930\u094d\u0928\u0932 \u0905\u092a\u0928\u0947 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\u094b\u0902 \u0915\u0947 \u0932\u093f\u090f \u0916\u094b\u0932\u0947\u0902 \u092f\u093e \u0915\u0939\u0940\u0902 \u0938\u0947 \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0905\u092a\u0928\u093e \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0915\u0930\u0947\u0902\u0964 \u0907\u0938 PC \u092a\u0930 solstone \u0910\u092a \u0905\u092c \u092d\u0940 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk170 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0915\u094b\u0921\n\nk171 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092a\u0947\u091c \u0928\u0939\u0940\u0902 \u0916\u0941\u0932 \u0938\u0915\u093e\n\nk172 = \u0907\u0938 \u0915\u094b\u0921 \u0915\u094b \u0938\u094d\u0915\u0948\u0928 \u0915\u0930\u0947\u0902 \u092f\u093e \u091c\u093f\u0938 \u0921\u093f\u0935\u093e\u0907\u0938 \u0915\u094b \u091c\u094b\u0921\u093c\u0928\u093e \u0939\u0948, \u0909\u0938 \u092a\u0930 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u0932\u093f\u0902\u0915 \u0916\u094b\u0932\u0947\u0902\u0964\n\nk173 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092a\u0947\u091c \u0916\u0941\u0932 \u0930\u0939\u093e \u0939\u0948\u2026\n\nk174 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092f\u0939 \u0932\u093f\u0902\u0915 \u0938\u093f\u0930\u094d\u092b\u093c \u0907\u0938 PC \u0915\u0947 solstone \u0910\u092a \u0915\u0947 \u0932\u093f\u090f \u0915\u093e\u092e \u0915\u0930\u0924\u093e \u0939\u0948\u0964 \u0932\u093f\u0902\u0915 \u0915\u0949\u092a\u0940 \u0939\u094b \u0917\u092f\u093e \u0939\u0948\u0964 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0909\u0938\u0947 solstone \u0910\u092a \u092e\u0947\u0902 \u092a\u0947\u0938\u094d\u091f \u0915\u0930\u0947\u0902\u0964\n\nk175 = \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u093e \u092f\u0939 \u0932\u093f\u0902\u0915 \u0938\u093f\u0930\u094d\u092b\u093c \u0907\u0938 PC \u0915\u0947 solstone \u0910\u092a \u0915\u0947 \u0932\u093f\u090f \u0915\u093e\u092e \u0915\u0930\u0924\u093e \u0939\u0948\u0964 \u091c\u094b\u0921\u093c\u0940 \u092c\u0928\u093e\u0928\u0947 \u0915\u0947 \u0932\u093f\u090f \u0907\u0938\u0947 \u0915\u0949\u092a\u0940 \u0915\u0930\u0947\u0902, \u092b\u093f\u0930 solstone \u0910\u092a \u092e\u0947\u0902 \u092a\u0947\u0938\u094d\u091f \u0915\u0930\u0947\u0902\u0964\n\nk176 = \u092c\u0948\u0915\u0905\u092a\n\nk177 = \u0921\u093f\u0935\u093e\u0907\u0938\n\nk178 = \u0939\u094b\u092e\n\nk179 = \u0938\u094d\u091f\u094b\u0930\u0947\u091c \u0915\u0940 \u091c\u0917\u0939\n\nk180 = \u091a\u0932\u0928\u0947 \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f\n\nk181 = \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u093e\n\nk182 = \u0905\u092a\u0921\u0947\u091f\n\nk183 = \u0906\u092a\u0938 \u092e\u0947\u0902 \u091c\u0941\u0921\u093c\u0947 \u091c\u0930\u094d\u0928\u0932\n\nk184 = \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0915\u0930\u0947\u0902\n\nk185 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u092c\u0902\u0926 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\u2026\n\nk186 = \u0905\u092a\u0928\u0947 \u091c\u0930\u094d\u0928\u0932 \u092e\u0947\u0902 \u0905\u092a\u0928\u093e \u0928\u093f\u091c\u0940 \u0928\u0947\u091f\u0935\u0930\u094d\u0915 \u091a\u093e\u0932\u0942 \u0915\u0930\u0947\u0902 \u2192\n\nk187 = \u0939\u091f\u093e\u090f\u0901\n\nk188 = { $name } \u0915\u0940 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0924\u0915 \u092a\u0939\u0941\u0901\u091a \u0939\u091f \u091c\u093e\u090f\u0917\u0940\u0964 \u092c\u093e\u0926 \u092e\u0947\u0902 \u0906\u092a \u0907\u0938\u0915\u0940 \u091c\u094b\u0921\u093c\u0940 \u092b\u093f\u0930 \u0938\u0947 \u092c\u0928\u093e \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk189 = \u092f\u0939 \u0921\u093f\u0935\u093e\u0907\u0938 \u0928\u0939\u0940\u0902 \u0939\u091f \u0938\u0915\u093e\n\nk190 = { $name } \u0939\u091f\u093e\u090f\u0901?\n\nk191 = \u092b\u093f\u0930 \u0938\u0947 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk192 = \u091a\u0932\u0928\u0947 \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u2192\n\nk193 = solstone \u0910\u092a\n\nk194 = \u0907\u0938 PC \u092a\u0930 \u091a\u0932\u0924\u093e \u0939\u0948\u0964 \u092e\u093e\u0907\u0915\u094d\u0930\u094b\u092b\u093c\u094b\u0928, \u0938\u094d\u0915\u094d\u0930\u0940\u0928 \u0914\u0930 \u0915\u0902\u092a\u094d\u092f\u0942\u091f\u0930 \u0915\u0940 \u0906\u0935\u093e\u091c\u093c, \u0924\u0940\u0928\u094b\u0902 \u0924\u092c \u0924\u0915 \u092c\u0902\u0926 \u0930\u0939\u0924\u0947 \u0939\u0948\u0902 \u091c\u092c \u0924\u0915 \u0906\u092a \u0909\u0928\u094d\u0939\u0947\u0902 \u091a\u093e\u0932\u0942 \u0928\u0939\u0940\u0902 \u0915\u0930\u0924\u0947\u0964\n\nk195 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932\n\nk196 = \u0907\u0938\u0938\u0947 \u0915\u094d\u092f\u093e \u0938\u0947\u091f \u0905\u092a \u0939\u094b\u0924\u093e \u0939\u0948\n\nk197 = \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u092b\u093c\u094b\u0932\u094d\u0921\u0930\n\nk198 = \u092f\u0939 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u0907\u0938 PC \u0915\u0947 \u0915\u093f\u0938\u0940 \u0926\u0942\u0938\u0930\u0947 \u091c\u0930\u094d\u0928\u0932 \u0938\u0947 \u091f\u0915\u0930\u093e\u0924\u093e \u0939\u0948\u0964 \u0915\u094b\u0908 \u0926\u0942\u0938\u0930\u093e \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u091a\u0941\u0928\u0947\u0902\u0964\n\nk199 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u091c\u094b \u092d\u0940 \u0930\u0916\u0924\u093e \u0939\u0948, \u0935\u0939 \u0907\u0938 PC \u092a\u0930 \u0907\u0938\u0940 \u092b\u093c\u094b\u0932\u094d\u0921\u0930 \u092e\u0947\u0902 \u0930\u0939\u0924\u093e \u0939\u0948\u0964\n\nk200 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0915\u0939\u093e\u0901 \u0930\u0939\u0924\u093e \u0939\u0948\n\nk201 = { $path } \u0935\u093e\u0932\u0947 \u091c\u0930\u094d\u0928\u0932 \u092a\u0930 \u0935\u093e\u092a\u0938 \u091c\u093e\u090f\u0901\n\nk202 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932\n\nk203 = \u0907\u0938 PC \u092a\u0930 \u0930\u0939\u0924\u093e \u0939\u0948 \u0914\u0930 \u0907\u0938\u092e\u0947\u0902 \u091c\u094b \u092d\u0940 \u091c\u093e\u0924\u093e \u0939\u0948, \u0909\u0938\u0947 \u0938\u0939\u0947\u091c\u0915\u0930 \u0930\u0916\u0924\u093e \u0939\u0948\u0964\n\nk204 = \u092e\u0949\u0921\u0932 \u0915\u0947 \u0905\u0928\u0941\u0930\u094b\u0927 \u0907\u0938 PC \u092a\u0930 \u0939\u0940 \u0930\u0939\u0924\u0947 \u0939\u0948\u0902\u0964 \"\u091c\u093e\u0930\u0940 \u0930\u0916\u0947\u0902\" \u091a\u0941\u0928\u0924\u0947 \u0939\u0940 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0936\u0941\u0930\u0942 \u0939\u094b\u0917\u093e\u0964\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = \u0907\u0938 PC \u092a\u0930\n\nk209 = \u092c\u0948\u0915\u0905\u092a \u0938\u0947 \u0930\u0940\u0938\u094d\u091f\u094b\u0930 \u0915\u0930\u0947\u0902\n\nk210 = \u0907\u0938 PC \u092e\u0947\u0902 \u0938\u093e\u0907\u0928 \u0907\u0928 \u0915\u0930\u0928\u0947 \u0915\u0947 \u092c\u093e\u0926 \u0905\u092a\u0928\u0947 \u0906\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0964\n\nk211 = \u0938\u0947\u091f\u0905\u092a \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk212 = 8 \u092e\u0947\u0902 \u0938\u0947 \u091a\u0930\u0923 { $n }\n\nk213 = \u0938\u0947\u091f\u0905\u092a \u092a\u0942\u0930\u093e \u0939\u094b\u0928\u0947 \u0938\u0947 \u092a\u0939\u0932\u0947 \u0930\u0941\u0915 \u0917\u092f\u093e\u0964\n\nk214 = \u0907\u0938\u092e\u0947\u0902 \u090f\u0915 \u092e\u093f\u0928\u091f \u0932\u0917 \u0938\u0915\u0924\u093e \u0939\u0948\u0964\n\nk215 = \u0906\u092a \u091c\u094b \u092d\u0940 \u091a\u0941\u0928\u0947\u0902, \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0907\u0938 PC \u092a\u0930 \u0939\u0940 \u0930\u0939\u0947\u0917\u093e\u0964 \u0907\u0938 \u091a\u0941\u0928\u093e\u0935 \u0938\u0947 \u0938\u093f\u0930\u094d\u092b\u093c \u092f\u0939 \u0924\u092f \u0939\u094b\u0924\u093e \u0939\u0948 \u0915\u093f \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u0939\u093e\u0901 \u0939\u094b\u0917\u093e\u0964\n\nk216 = \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923\n\nk217 = \u0907\u0938\u0938\u0947 \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u094b \u0905\u092a\u0928\u0947 \u092a\u093e\u0938 \u0930\u0916\u0940 \u091a\u0940\u091c\u093c\u0947\u0902 \u0938\u092e\u091d\u0928\u0947 \u092e\u0947\u0902 \u092e\u0926\u0926 \u092e\u093f\u0932\u0924\u0940 \u0939\u0948\u0964 \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u0939\u093e\u0901 \u0939\u094b, \u092f\u0939 \u0938\u0947\u091f\u0905\u092a \u092e\u0947\u0902 \u092f\u093e \u092c\u093e\u0926 \u092e\u0947\u0902 \u091a\u0941\u0928 \u0938\u0915\u0924\u0947 \u0939\u0948\u0902\u0964\n\nk218 = \u0935\u093f\u0936\u094d\u0932\u0947\u0937\u0923 \u0915\u0939\u093e\u0901 \u0939\u094b\u0924\u093e \u0939\u0948?\n\nk219 = \u0906\u092a\u0915\u0947 \u091c\u0930\u094d\u0928\u0932 \u0915\u093e \u0938\u0947\u091f\u0905\u092a \u091c\u093e\u0930\u0940 \u0939\u0948\n\nk220 = File Explorer \u092e\u0947\u0902 \u0926\u093f\u0916\u093e\u090f\u0901\n\nk221 = \u0938\u093e\u0907\u0928 \u0907\u0928 \u092a\u0930 \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk228 = \u0938\u093e\u0907\u0928 \u0907\u0928 \u0915\u0930\u0924\u0947 \u0938\u092e\u092f \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0915\u0930\u0947\u0902\n\nk229 = \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u093e\n\nk230 = \u091c\u0930\u094d\u0928\u0932 \u0915\u0940 \u0938\u094d\u0925\u093f\u0924\u093f \u092a\u0922\u093c\u0940 \u0928\u0939\u0940\u0902 \u091c\u093e \u0938\u0915\u0940\n\nk231 = \u092e\u0949\u0921\u0932 \u0915\u093e \u0938\u0947\u091f\u0905\u092a \u091c\u093e\u0930\u0940 \u0939\u0948\n\nk232 = \u0907\u0938 PC \u0915\u0940 \u091c\u093e\u0901\u091a \u091c\u093e\u0930\u0940 \u0939\u0948\n\nk233 = \u092e\u0949\u0921\u0932 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u0947 \u0939\u0948\u0902\n\nk234 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0924\u0948\u092f\u093e\u0930 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk235 = \u0906\u092a\u0915\u093e \u091c\u0930\u094d\u0928\u0932 \u0936\u0941\u0930\u0942 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk236 = \u0930\u094b\u0915\u0947\u0902\n\nk237 = journal\n\nk238 = \u092b\u093f\u0930 \u0915\u094b\u0936\u093f\u0936 \u0915\u0930\u0947\u0902\n\nk239 = \u092e\u093e\u0932\u0942\u092e \u0928\u0939\u0940\u0902\n\nk240 = \u092c\u093f\u0928\u093e \u0928\u093e\u092e \u0915\u093e \u0921\u093f\u0935\u093e\u0907\u0938\n\nk241 = couldn't complete that update action. try again.\n\nk242 = \u0905\u092a\u0921\u0947\u091f \u0905\u092a\u0928\u0947 \u0906\u092a \u091c\u093e\u0901\u091a\u0947\u0902\n\nk243 = \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0905\u092a\u0921\u0947\u091f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk244 = \u0905\u092a\u0928\u0947 \u0906\u092a \u0905\u092a\u0921\u0947\u091f\n\nk245 = \u091c\u092c \u092f\u0939 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u0905\u0928\u0941\u092e\u0924\u093f \u0926\u0947\u0917\u093e, \u0924\u092c \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0907\u0938\u0947 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0917\u093e\u0964\n\nk246 = \u0935\u0930\u094d\u0936\u0928 { $target } \u0909\u092a\u0932\u092c\u094d\u0927 \u0939\u0948\n\nk247 = \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0947\u0902\n\nk248 = \u0905\u092d\u0940 \u091c\u093e\u0901\u091a\u0947\u0902\n\nk249 = \u091c\u093e\u0901\u091a \u091c\u093e\u0930\u0940 \u0939\u0948\u2026\n\nk250 = \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u091a\u0941\u0915\u093e \u0939\u0948\u0964 \u0928\u090f \u0935\u0930\u094d\u0936\u0928 \u0915\u0940 \u091c\u093e\u0901\u091a \u091c\u093e\u0930\u0940 \u0939\u0948\u2026\n\nk251 = \u0939\u0930 \u0926\u093f\u0928\n\nk252 = \u0907\u0938 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u0915\u093e \u0921\u0947\u091f\u093e \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u092e\u093e\u092a\u093e \u091c\u093e\u0924\u093e \u0939\u0948, \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk253 = \u092f\u0939 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0928\u0939\u0940\u0902 \u0926\u0947\u0924\u093e, \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk254 = \u092f\u0939 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u0930\u094b\u092e\u093f\u0902\u0917 \u092a\u0930 \u0939\u0948, \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk255 = \u0907\u0938 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u092a\u0930 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0940 \u0905\u0928\u0941\u092e\u0924\u093f \u0939\u0948 \u092f\u093e \u0928\u0939\u0940\u0902, \u092a\u0924\u093e \u0928\u0939\u0940\u0902\u0964 \u0907\u0938\u0932\u093f\u090f \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0930\u0941\u0915\u093e \u0939\u0948\u0964\n\nk256 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk257 = \u0928\u090f \u0935\u0930\u094d\u0936\u0928 \u0915\u093e \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u092a\u0942\u0930\u093e \u0939\u094b\u0928\u0947 \u0924\u0915 \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0939\u0941\u0906 \u0930\u0939\u0947\u0917\u093e\u0964\n\nk258 = { $target } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk259 = \u091c\u0930\u094d\u0928\u0932 \u091c\u093e\u0901\u091a \u092a\u0942\u0930\u0940 \u0928\u0939\u0940\u0902 \u0915\u0930 \u0938\u0915\u093e\u0964\n\nk260 = \u091c\u0930\u094d\u0928\u0932 \u091c\u093e\u0901\u091a \u092a\u0942\u0930\u0940 \u0928\u0939\u0940\u0902 \u0915\u0930 \u0938\u0915\u093e\u0964 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092d\u0940 \u092f\u0939\u0940\u0902 \u0939\u0948\u0964\n\nk261 = \u091c\u093e\u0901\u091a \u0935\u093f\u092b\u0932 \u0939\u0941\u0908\n\nk262 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\u0964\n\nk263 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\u0964 \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0905\u092c \u092d\u0940 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0939\u0941\u0906 \u0939\u0948\u0964\n\nk264 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0935\u093f\u092b\u0932 \u0939\u0941\u0906\n\nk265 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092d\u0940 \u092f\u0939\u0940\u0902 \u0939\u0948\u0964 \u0905\u0917\u0932\u0940 \u092c\u093e\u0930 \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u0947 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0917\u093e\u0964\n\nk266 = \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092c \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\u0964 \u0905\u092a\u0921\u0947\u091f \u0915\u0947 \u0932\u093f\u090f \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0947\u0902\u0964\n\nk267 = \u0905\u092a\u0921\u0947\u091f \u092a\u0942\u0930\u093e \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk268 = \u0905\u092a\u0921\u0947\u091f \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u094b \u0938\u0915\u093e\u0964 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u093f\u092f\u093e \u0917\u092f\u093e \u0905\u092a\u0921\u0947\u091f \u0905\u092d\u0940 \u092f\u0939\u0940\u0902 \u0939\u0948\u0964\n\nk269 = \u0905\u092a\u0921\u0947\u091f \u0936\u0941\u0930\u0942 \u0928\u0939\u0940\u0902 \u0939\u0941\u0906\n\nk270 = journal { $version }\n\nk271 = \u0915\u093f\u0924\u0928\u0940 \u092c\u093e\u0930\n\nk272 = \u0905\u092d\u0940 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0902\n\nk273 = \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0905\u092a\u0921\u0947\u091f \u0932\u0917\u093e \u0930\u0939\u093e \u0939\u0948\u0964\n\nk274 = { $downloaded } \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0939\u094b \u0930\u0939\u093e \u0939\u0948\n\nk275 = \u0905\u092d\u0940-\u0905\u092d\u0940\n\nk276 = \u0906\u0916\u093f\u0930\u0940 \u091c\u093e\u0901\u091a { $relative }\n\nk277 = \u0939\u0930 \u092e\u0939\u0940\u0928\u0947\n\nk278 = \u0905\u092a\u0921\u0947\u091f \u0915\u0947 \u0932\u093f\u090f \u0915\u092d\u0940 \u091c\u093e\u0901\u091a \u0928\u0939\u0940\u0902 \u0939\u0941\u0908\n\nk279 = \u0907\u0938\u094d\u0924\u0947\u092e\u093e\u0932 \u0915\u093e \u0915\u094b\u0908 \u0921\u0947\u091f\u093e \u0928\u0939\u0940\u0902 \u092d\u0947\u091c\u093e \u091c\u093e\u0924\u093e\u0964 \u091c\u093e\u0901\u091a \u0915\u0947 \u0926\u094c\u0930\u093e\u0928 \u0935\u0930\u094d\u0936\u0928 \u0915\u0940 \u0938\u0942\u091a\u0940 \u092e\u0901\u0917\u093e\u0908 \u091c\u093e\u0924\u0940 \u0939\u0948\u0964 \u092c\u0948\u0915\u0917\u094d\u0930\u093e\u0909\u0902\u0921 \u092e\u0947\u0902 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0938\u093f\u0930\u094d\u092b\u093c \u0910\u0938\u0947 \u0915\u0928\u0947\u0915\u094d\u0936\u0928 \u092a\u0930 \u0939\u094b\u0924\u093e \u0939\u0948 \u091c\u093f\u0938 \u092a\u0930 \u0915\u094b\u0908 \u0930\u094b\u0915 \u0928 \u0939\u094b\u0964\n\nk280 = \u0935\u0930\u094d\u0936\u0928 { $downloaded } \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0939\u094b \u091a\u0941\u0915\u093e \u0939\u0948\u0964 \u0905\u0917\u0932\u0940 \u092c\u093e\u0930 \u091c\u0930\u094d\u0928\u0932 \u0910\u092a \u0936\u0941\u0930\u0942 \u0939\u094b\u0928\u0947 \u092a\u0930 \u091c\u0930\u094d\u0928\u0932 \u0907\u0938\u0947 \u0907\u0902\u0938\u094d\u091f\u0949\u0932 \u0915\u0930\u0947\u0917\u093e\u0964\n\nk281 = \u092b\u093f\u0930 \u091c\u093e\u0901\u091a\u0947\u0902\n\nk282 = \u092b\u093f\u0930 \u0921\u093e\u0909\u0928\u0932\u094b\u0921 \u0915\u0930\u0947\u0902\n\nk283 = \u092f\u0939 \u092c\u093f\u0932\u094d\u0921 \u0905\u092a\u0928\u0947 \u0906\u092a \u0905\u092a\u0921\u0947\u091f \u0915\u0940 \u091c\u093e\u0901\u091a \u0928\u0939\u0940\u0902 \u0915\u0930 \u0938\u0915\u0924\u093e\u0964\n\nk284 = \u0905\u092a\u0921\u0947\u091f \u0909\u092a\u0932\u092c\u094d\u0927 \u0928\u0939\u0940\u0902 \u0939\u0948\u0902\n\nk285 = \u091c\u0930\u094d\u0928\u0932 \u0938\u092c\u0938\u0947 \u0928\u090f \u0935\u0930\u094d\u0936\u0928 \u092a\u0930 \u0939\u0948\n\nk286 = \u0939\u0930 \u0939\u092b\u093c\u094d\u0924\u0947\n\nk287 = \u0915\u094d\u092f\u093e \u0939\u0941\u0906\n\nk288 = \u0906\u092a\u0915\u0947 \u0921\u093f\u0935\u093e\u0907\u0938\n\n",
"zh-Hans": "k0 = \u914d\u5bf9\u8bbe\u5907\n\nk1 = \u6253\u5f00\u7ec8\u7aef\n\nk2 = \u4ec0\u4e48\u90fd\u6ca1\u6709\u79fb\u52a8\u3002\u4f60\u7684 journal \u4e00\u76f4\u90fd\u5728\u8fd9\u91cc\u3002\n\nk3 = \u5907\u4efd\u53ef\u4fdd\u62a4\u4f60\u7684 journal\u3002\u524d\u5f80\u4f60\u7684 journal \u8bbe\u7f6e\u5907\u4efd\u3002\n\nk4 = \u5907\u4efd\n\nk5 = solstone\n\nk6 = \u4f60\u7684\u6d4f\u89c8\u5668\u6ca1\u6709\u6253\u5f00\u3002\n\nk7 = \u5728\u6d4f\u89c8\u5668\u91cc\u5b8c\u6210\u8bbe\u7f6e\u540e\uff0c\u6b64\u7a97\u53e3\u4f1a\u8fdb\u5165\u4e0b\u4e00\u6b65\u3002\n\nk8 = \u5728\u4f60\u7684\u6d4f\u89c8\u5668\u91cc\u5b8c\u6210\u8bbe\u7f6e\n\nk9 = \u53d6\u6d88\n\nk10 = \u9009\u62e9\n\nk11 = \u5173\u95ed\n\nk12 = \u8fd9\u662f\u4f60\u7684 journal\n\nk13 = \u7ee7\u7eed\n\nk14 = \u5728 solstone \u5e94\u7528\u91cc\u7ee7\u7eed\n\nk15 = \u5df2\u590d\u5236 \u2713\n\nk16 = \u5df2\u590d\u5236\n\nk17 = \u590d\u5236\n\nk18 = \u65e0\u6cd5\u590d\u5236\u3002\u9009\u4e2d\u6587\u672c\u518d\u590d\u5236\u3002\n\nk19 = \u590d\u5236\u914d\u5bf9\u94fe\u63a5\n\nk20 = { $time } \u540e\u8fc7\u671f\n\nk21 = \u914d\u5bf9\u4e00\u53f0\u8bbe\u5907\uff0c\u5b83\u5c31\u4f1a\u52a0\u5165\u4f60\u7684 journal\u3002\n\nk22 = \u8fd8\u6ca1\u6709\u8bbe\u5907\n\nk23 = \u65e0\u6cd5\u52a0\u8f7d\u4f60\u7684\u8bbe\u5907\n\nk24 = \u6b63\u5728\u52a0\u8f7d\u8bbe\u5907\u2026\n\nk25 = \u5148\u542f\u52a8 journal\uff0c\u7136\u540e\u91cd\u8bd5\u3002\n\nk26 = \u4f60\u7684 journal \u6ca1\u6709\u5728\u8fd0\u884c\n\nk27 = \u53e6\u4e00\u4e2a journal\n\nk28 = \u8bbe\u5907\n\nk29 = \u5df2\u7528\u78c1\u76d8\u7a7a\u95f4\n\nk30 = \u672a\u5728\u8fd0\u884c\n\nk31 = \u672a\u5728\u8fd0\u884c\n\nk32 = \u6b63\u5728\u8fd0\u884c\n\nk33 = \u6b63\u5728\u542f\u52a8\u2026\n\nk34 = \u5df2\u505c\u6b62\n\nk35 = \u6b63\u5728\u505c\u6b62\u2026\n\nk36 = \u4e0b\u8f7d\u7528\u4e8e windows \u7684 solstone \u5e94\u7528\n\nk37 = { $done } / { $total }\n\nk38 = task_installed \u5fc5\u987b\u662f\u5e03\u5c14\u503c\n\nk39 = journal \u6ca1\u6709\u8bf4\u660e\u539f\u56e0\n\nk40 = \u65e0\u6cd5\u8fd0\u884c { \"solstone journal\" }\uff1a{ $error }\n\nk41 = \u8fd9\u6b21\u4e0b\u8f7d\u4e0e\u5c4f\u5e55\u4e0a\u663e\u793a\u7684\u4e0d\u4e00\u81f4\u3002\n\nk42 = \u672a\u77e5\u7684\u6d41\u7a0b\u610f\u56fe { $intent }\n\nk43 = \u627e\u4e0d\u5230\u8be5\u6587\u4ef6\u5939\n\nk44 = \u9009\u62e9\u4f60\u7684 journal \u6240\u5728\u7684\u4f4d\u7f6e\n\nk45 = \u9996\u6b21\u8bbe\u7f6e\u5df2\u5728 solstone \u5e94\u7528\u4e2d\u5f00\u59cb\u3002\u6253\u5f00\u8be5\u5e94\u7528\u5b8c\u6210\u8bbe\u7f6e\u3002\n\nk46 = \u65e0\u6cd5\u8df3\u8fc7\u5e94\u7528\u8bbe\u7f6e\u3002\u9000\u51fa\u5e76\u91cd\u65b0\u6253\u5f00 journal \u5e94\u7528\uff0c\u67e5\u770b\u9996\u6b21\u8bbe\u7f6e\u3002\n\nk47 = \u65e0\u6cd5\u5728 solstone \u5e94\u7528\u91cc\u7ee7\u7eed\u3002\u518d\u8bd5\u4e00\u6b21\u3002\n\nk48 = \u56fe\u6807\u56fe\u50cf\u4e0d\u662f\u5b57\u8282\n\nk49 = \u56fe\u6807\u56fe\u50cf\u8fc7\u591a\n\nk50 = \u6ca1\u6709\u56fe\u6807\u56fe\u50cf\n\nk51 = \u6ca1\u6709\u56fe\u6807\u56fe\u50cf\n\nk52 = \u6ca1\u6709\u56fe\u6807\u5c3a\u5bf8\n\nk53 = { $side } px \u7684\u56fe\u6807\u56fe\u50cf\u4e0d\u662f { $side } px \u7684 PNG\n\nk54 = \u610f\u5916\u7684\u56fe\u6807\u5c3a\u5bf8 { $side }\n\nk55 = \u8fd9\u4e0d\u662f\u4f60\u7684 journal \u7684\u5730\u5740\n\nk56 = journal \u6ca1\u6709\u5e94\u7b54\n\nk57 = \u4f60\u7684 journal \u5e94\u7b54\u4e86 { $status }\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = \u8fd9\u4e2a\u6807\u8bb0\u4e0d\u662f\u5c4f\u5e55\u4e0a\u7684\u90a3\u4e2a\n\nk60 = \u53e6\u4e00\u9879\u64cd\u4f5c\u5df2\u5728\u8fd0\u884c\u3002\u7b49\u5b83\u7ed3\u675f\u540e\u518d\u91cd\u8bd5\u3002\n\nk61 = \u8fd9\u4e2a\u9875\u9762\u4e0d\u662f\u6b64\u5e94\u7528\u4f1a\u6253\u5f00\u7684\u9875\u9762\n\nk62 = \u8fd9\u4e0d\u662f\u914d\u5bf9\u94fe\u63a5\n\nk63 = \u7f3a\u5c11 on \u53c2\u6570\n\nk64 = \u65e0\u6cd5\u4fdd\u5b58\u4f60\u7684 journal \u5217\u8868\u3002\u68c0\u67e5\u5e94\u7528\u8bbe\u7f6e\u6587\u4ef6\u540e\u518d\u91cd\u8bd5\u3002\n\nk65 = \u610f\u5916\u7684\u91cd\u5b9a\u5411\u76ee\u7684\u5730\n\nk66 = \u672a\u77e5\u8bf7\u6c42 { $command }\n\nk67 = { $method } { $path } \u4e0d\u662f\u6b64\u5e94\u7528\u4f7f\u7528\u7684 journal \u8def\u7531\n\nk68 = \u8fd9\u53f0 PC \u7f3a\u5c11 Microsoft Edge WebView2 Runtime\u3002\u4ece Microsoft \u5b89\u88c5 WebView2 Runtime\uff0c\u7136\u540e\u91cd\u65b0\u6253\u5f00 journal\u3002\n\nk69 = \u6b64\u6784\u5efa\u4e2d\u7684\u539f\u751f\u9996\u6b21\u8bbe\u7f6e\u64cd\u4f5c\u4e0d\u53ef\u7528\n\nk70 = \u66f4\u6362 journal \u4e4b\u524d\uff0c\u5148\u5728 solstone \u5e94\u7528\u4e2d\u5b8c\u6210\u9996\u6b21\u8bbe\u7f6e\u3002\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = \u9996\u6b21\u8bbe\u7f6e\u6587\u6848\u7684 JSON \u65e0\u6548\uff1a{ $error }\n\nk73 = \u6b64\u6784\u5efa\u4e2d\u7684\u9996\u6b21\u8bbe\u7f6e\u987a\u5e8f\u4e0d\u53ef\u7528\n\nk74 = \u65e0\u6cd5\u5f00\u59cb\u9996\u6b21\u8bbe\u7f6e\uff1a{ $error }\n\nk75 = \u65e0\u6cd5\u8bfb\u53d6 journal \u7684\u9996\u6b21\u8bbe\u7f6e\u72b6\u6001\n\nk76 = \u9996\u6b21\u8bbe\u7f6e\u6ca1\u6709\u5b8c\u6210\n\nk77 = \u9996\u6b21\u8bbe\u7f6e\u6ca1\u6709\u5b8c\u6210\uff1a{ $error }\n\nk78 = windows \u65e0\u6cd5\u6253\u5f00 { $target }\n\nk79 = couldn't open that folder.\n\nk80 = \u65e0\u6cd5\u6253\u5f00\u767b\u5f55\u65f6\u7684\u542f\u52a8\u5217\u8868\uff08windows \u9519\u8bef { $opened }\uff09\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = \u65e0\u6cd5\u66f4\u6539\u767b\u5f55\u65f6\u7684\u542f\u52a8\u5217\u8868\uff08windows \u9519\u8bef { $result }\uff09\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = journal \u6ca1\u6709\u62a5\u544a\u72b6\u6001\n\nk85 = \u610f\u5916\u7684\u72b6\u6001\u6a21\u5f0f { $schema }\n\nk86 = \u65e0\u6cd5\u4fdd\u5b58\u8fd9\u4e00\u6b65\u3002\u518d\u8bd5\u4e00\u6b21\u3002\n\nk87 = \u65e0\u6cd5\u6253\u5f00\u7ec8\u7aef\uff1a{ $error }\n\nk88 = \u672a\u77e5\u7684\u601d\u8003\u9009\u9879\n\nk89 = \u672c\u5730\u601d\u8003\u5728\u8fd9\u53f0\u8bbe\u5907\u4e0a\u4e0d\u53ef\u7528\n\nk90 = journal \u5e94\u7528\u65e0\u6cd5\u6253\u5f00\u5b83\u7684\u7a97\u53e3\u3002{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = \u72b6\u6001\n\nk93 = \u6b63\u5728\u8fd0\u884c\n\nk94 = \u8fd9\u4e2a\u5e94\u7528\u8ba9\u4f60\u7684 journal \u5728\u8fd9\u53f0 PC \u4e0a\u4fdd\u6301\u8fd0\u884c\u3002\u4f60\u7684 journal \u672c\u8eab\u5728\u4f60\u7684\u6d4f\u89c8\u5668\u91cc\u6253\u5f00\u3002\n\nk95 = \u4f60\u7684 journal\uff0c\u4e00\u76ee\u4e86\u7136\n\nk96 = \u5df2\u627e\u5230 journal\n\nk97 = \u4e0a\u6b21\u51fa\u73b0 { $relative }\n\nk98 = \u4e0a\u6b21\u51fa\u73b0\uff1a\u521a\u521a\n\nk99 = \u4e0a\u6b21\u51fa\u73b0\uff1a\u521a\u521a \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk100 = \u4e0a\u6b21\u51fa\u73b0 { $relative } \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk101 = \u4e0a\u6b21\u51fa\u73b0\u65f6\u95f4\u672a\u77e5\n\nk102 = \u4e0a\u6b21\u51fa\u73b0\u65f6\u95f4\u672a\u77e5 \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk103 = \u6253\u5f00\u65b0\u7684\u914d\u5bf9\u94fe\u63a5\u6765\u914d\u5bf9\u8bbe\u5907\u3002\n\nk104 = \u914d\u5bf9\u94fe\u63a5\u5df2\u8fc7\u671f\n\nk105 = \u5b58\u50a8\u4f4d\u7f6e\n\nk106 = \u8981\u5207\u6362 journal\uff0c\u5148\u5728 solstone \u5e94\u7528\u4e2d\u5b8c\u6210\u9996\u6b21\u8bbe\u7f6e\uff0c\u6216\u8df3\u8fc7\u8be5\u6b65\u9aa4\u3002\u4e4b\u540e\u4f60\u53ef\u4ee5\u5728\u201c\u8bbe\u5907\u201d\u4e2d\u914d\u5bf9\u8be5\u5e94\u7528\u3002\n\nk107 = \u8df3\u8fc7\u5e94\u7528\u8bbe\u7f6e\n\nk108 = \u9996\u6b21\u8bbe\u7f6e\u4f1a\u505c\u6b62\u3002\n\nk109 = \u5982\u679c\u4f60\u5728\u90a3\u91cc\u6062\u590d\u8fd9\u4e2a journal \u7684\u5907\u4efd\uff0c\u65b0\u7684 journal \u4f1a\u63a5\u7ba1\u5b83\uff0c\u800c\u8fd9\u4e2a journal \u4f1a\u505c\u6b62\u5907\u4efd\uff0c\u76f4\u5230\u4f60\u518d\u6b21\u6253\u5f00\u5907\u4efd\u3002\n\nk110 = \u8fd9\u53f0 PC \u4e0a\u7684\u5176\u4ed6 journal\n\nk111 = \u4e24\u8005\u6709\u76f8\u540c\u7684\u6807\u8bb0\uff0c\u6240\u4ee5\u4f60\u7684\u8bbe\u5907\u4f1a\u8fde\u4e0a\u6b63\u5728\u8fd0\u884c\u7684\u90a3\u4e2a\u3002\n\nk112 = { $path } \u91cc\u7684 journal \u4e0e\u8fd9\u4e2a journal \u5171\u7528\u7531 sol pbc \u8fd0\u8425\u7684\u52a0\u5bc6\u5907\u4efd\uff0c\u540c\u4e00\u65f6\u95f4\u53ea\u80fd\u6709\u4e00\u4e2a\u4f7f\u7528\u8fd9\u9879\u5907\u4efd\u3002\u5982\u679c\u8fd9\u4e2a journal \u505c\u6b62\u5907\u4efd\uff0c\u5728\u5907\u4efd\u4e2d\u91cd\u65b0\u6253\u5f00\u5b83\u3002\n\nk113 = \u5f00\u59cb\u65b0\u7684 journal\n\nk114 = \u4f4d\u4e8e { $path } \u7684 journal \u4f1a\u505c\u6b62\u8fd0\u884c\uff0c\u5185\u5bb9\u539f\u6837\u4fdd\u7559\u5728\u539f\u5904\u3002\u63a5\u4e0b\u6765\u5c06\u8fdb\u5165\u9996\u6b21\u8bbe\u7f6e\uff0c\u4f60\u53ef\u4ee5\u4ece\u5907\u4efd\u6062\u590d\u3002\n\nk115 = \u5f00\u59cb\u65b0\u7684 journal\uff1f\n\nk116 = \u4f60\u7684 journal \u4f1a\u505c\u6b62\uff0c\u5e76\u539f\u6837\u7559\u5728\u5b83\u7684\u6587\u4ef6\u5939\u91cc\u3002\u9996\u6b21\u8bbe\u7f6e\u671f\u95f4\u4f60\u53ef\u4ee5\u4ece\u5907\u4efd\u6062\u590d\uff0c\u4e5f\u53ef\u4ee5\u5728\u8fd9\u91cc\u56de\u5230\u8fd9\u4e2a journal\u3002\n\nk117 = \u5207\u6362\n\nk118 = \u4f4d\u4e8e { $path } \u7684 journal \u4f1a\u505c\u6b62\u8fd0\u884c\uff0c\u5185\u5bb9\u539f\u6837\u4fdd\u7559\u5728\u539f\u5904\u3002\u4f60\u53ef\u4ee5\u5728\u8fd9\u91cc\u5207\u6362\u56de\u6765\u3002\n\nk119 = \u5207\u6362\u5230 { $path } \u91cc\u7684 journal\uff1f\n\nk120 = \u5207\u6362\u5230\u8fd9\u4e2a journal\n\nk121 = \u5728\u8fd9\u53f0 PC \u4e0a\u521b\u5efa\u4f60\u7684 journal\n\nk122 = \u6e05\u9664\u4eea\u8868\u76d8 PIN\n\nk123 = \u4f60\u7684\u8bb0\u5fc6\u4f1a\u7559\u5728\u4f60\u7684 journal \u4e2d\u3002\u6bcf\u53f0\u8bbe\u5907\u4e0a\u7684\u4eea\u8868\u76d8\u90fd\u5c06\u76f4\u63a5\u6253\u5f00\uff0c\u65e0\u9700 PIN\u3002\n\nk124 = \u6e05\u9664 PIN\n\nk125 = \u65e0\u6cd5\u6e05\u9664\u4eea\u8868\u76d8 PIN\u3002\u91cd\u8bd5\u3002\n\nk126 = \u4eea\u8868\u76d8 PIN \u5df2\u5173\u95ed\u3002\n\nk127 = \u6e05\u9664\u4eea\u8868\u76d8 PIN\uff1f\n\nk128 = \u4f60\u7684 journal\uff0c\u8fd8\u6ca1\u8bbe\u7f6e\u597d\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = \u4f60\u7684\u00b7journal\n\nk131 = \u4f60\u7684 journal \u6807\u8bb0\u76ee\u524d\u4e0d\u53ef\u7528\n\nk132 = \u6807\u8bb0\u00b7\u4e0d\u53ef\u7528\n\nk133 = \u6b63\u5728\u4e0b\u8f7d\u2026\n\nk134 = \u4fee\u590d\u6216\u91cd\u65b0\u5b89\u88c5 journal \u5e94\u7528\uff0c\u7136\u540e\u91cd\u65b0\u542f\u52a8\u4f60\u7684 journal\u3002\n\nk135 = \u4e0d\u518d\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\u4f60\u7684 journal\uff1f\u73b0\u5728\u7ecf\u7531\u4f60\u7684\u7f51\u7edc\u8fde\u63a5\u7684\u4efb\u4f55\u8bbe\u5907\u90fd\u4f1a\u65ad\u5f00\u3002\n\nk136 = \u505c\u6b62\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk137 = \u4e0d\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk138 = \u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u4ecd\u7136\u53ef\u4ee5\u4ece\u8fd9\u91cc\u914d\u5bf9\uff0c\u4f60\u7684\u4e13\u7528\u7f51\u7edc\u5f00\u542f\u540e\uff0c\u53e6\u4e00\u53f0\u8bbe\u5907\u4e5f\u53ef\u4ee5\u3002\u8981\u901a\u8fc7\u4f60\u81ea\u5df1\u7684\u7f51\u7edc\u914d\u5bf9\u624b\u673a\u6216\u53e6\u4e00\u53f0\u7535\u8111\uff0c\u5c31\u628a\u4f60\u7684 journal \u5bf9\u5b83\u5f00\u653e\u3002\n\nk139 = \u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u4ecd\u7136\u53ef\u4ee5\u4ece\u8fd9\u91cc\u914d\u5bf9\uff0c\u4f60\u7684\u4e13\u7528\u7f51\u7edc\u5f00\u542f\u540e\uff0c\u53e6\u4e00\u53f0\u8bbe\u5907\u4e5f\u53ef\u4ee5\u3002\u8981\u901a\u8fc7\u4f60\u81ea\u5df1\u7684\u7f51\u7edc\u914d\u5bf9\u624b\u673a\u6216\u53e6\u4e00\u53f0\u7535\u8111\uff0c\u5c31\u628a\u4f60\u7684 journal \u5bf9\u5b83\u5f00\u653e\u3002windows \u968f\u540e\u53ef\u80fd\u4f1a\u8be2\u95ee journal \u80fd\u5426\u4f7f\u7528\u7f51\u7edc\uff0c\u5982\u679c\u662f\u6807\u51c6\u8d26\u6237\uff0c\u5c31\u5fc5\u987b\u7531\u7ba1\u7406\u5458\u5141\u8bb8\u5b83\u3002\n\nk140 = \u65e0\u6cd5\u66f4\u6539\u4f60\u7684 journal \u662f\u5426\u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\u3002\u91cd\u8bd5\u3002\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = \u8bbe\u5907\u73b0\u5728\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\u3002\n\nk143 = \u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk144 = \u5728\u201c\u4f60\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\n\nk145 = \u5728\u201c\u4f60\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\u5982\u679c windows \u6ca1\u6709\u8be2\u95ee\uff0c\u800c\u8bbe\u5907\u4ecd\u7136\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\uff0cwindows \u91cc\u5148\u524d\u7684\u9009\u62e9\u53ef\u80fd\u6b63\u5728\u963b\u6b62 journal\u3002\u7ba1\u7406\u5458\u53ef\u4ee5\u5728 Windows \u5b89\u5168\u4e2d\u5fc3\u7684\u201c\u9632\u706b\u5899\u548c\u7f51\u7edc\u4fdd\u62a4\u201d \u203a \u201c\u5141\u8bb8\u5e94\u7528\u901a\u8fc7\u9632\u706b\u5899\u201d\u4e2d\u5141\u8bb8\u5b83\u3002\n\nk146 = \u5bf9\u4f60\u7684\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\n\nk147 = \u540c\u4e00\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u53ef\u4ee5\u76f4\u63a5\u4e0e\u4f60\u7684 journal \u914d\u5bf9\u3002\n\nk148 = \u540c\u4e00\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u53ef\u4ee5\u76f4\u63a5\u4e0e\u4f60\u7684 journal \u914d\u5bf9\u3002\u5982\u679c windows \u6ca1\u6709\u8be2\u95ee\uff0c\u800c\u8bbe\u5907\u4ecd\u7136\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\uff0cwindows \u91cc\u5148\u524d\u7684\u9009\u62e9\u53ef\u80fd\u6b63\u5728\u963b\u6b62 journal\u3002\u7ba1\u7406\u5458\u53ef\u4ee5\u5728 Windows \u5b89\u5168\u4e2d\u5fc3\u7684\u201c\u9632\u706b\u5899\u548c\u7f51\u7edc\u4fdd\u62a4\u201d \u203a \u201c\u5141\u8bb8\u5e94\u7528\u901a\u8fc7\u9632\u706b\u5899\u201d\u4e2d\u5141\u8bb8\u5b83\u3002\n\nk149 = \u5728\u201c\u4f60\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\u4f60\u5728\u81ea\u5df1\u7684 journal \u7684\u667a\u80fd\u4f53\u91cc\u5173\u95ed\u5b83\u4e4b\u540e\uff0c\u4f60\u7684 journal \u5c31\u4e0d\u518d\u5bf9\u8fd9\u4e9b\u8bbe\u5907\u5f00\u653e\u3002\n\nk150 = \u5728\u201c\u4f60\u7f51\u7edc\u4e0a\u7684\u667a\u80fd\u4f53\u201d\u5f00\u542f\u671f\u95f4\uff0c\u4f60\u7684 journal \u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u4fdd\u6301\u5f00\u653e\u3002\u4f60\u5728\u81ea\u5df1\u7684 journal \u7684\u667a\u80fd\u4f53\u91cc\u5173\u95ed\u5b83\u4e4b\u540e\uff0c\u4f60\u7684 journal \u5c31\u4e0d\u518d\u5bf9\u8fd9\u4e9b\u8bbe\u5907\u5f00\u653e\u3002\u5982\u679c windows \u6ca1\u6709\u8be2\u95ee\uff0c\u800c\u8bbe\u5907\u4ecd\u7136\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\uff0cwindows \u91cc\u5148\u524d\u7684\u9009\u62e9\u53ef\u80fd\u6b63\u5728\u963b\u6b62 journal\u3002\u7ba1\u7406\u5458\u53ef\u4ee5\u5728 Windows \u5b89\u5168\u4e2d\u5fc3\u7684\u201c\u9632\u706b\u5899\u548c\u7f51\u7edc\u4fdd\u62a4\u201d \u203a \u201c\u5141\u8bb8\u5e94\u7528\u901a\u8fc7\u9632\u706b\u5899\u201d\u4e2d\u5141\u8bb8\u5b83\u3002\n\nk151 = \u4ece\u672a\u8fde\u63a5\n\nk152 = \u4ece\u672a\u8fde\u63a5 \u00b7 \u914d\u5bf9\u65f6\u95f4\uff1a{ $date }\n\nk153 = \u6253\u5f00\u5907\u4efd\n\nk154 = \u6253\u5f00\u9996\u6b21\u8bbe\u7f6e\u9875\u9762\n\nk155 = \u6253\u5f00\u65b0\u7684\u914d\u5bf9\u94fe\u63a5\n\nk156 = \u6253\u5f00\u4f60\u7684 journal\n\nk157 = \u4e00\u53f0\u7535\u8111\u4e00\u6b21\u53ea\u80fd\u8fd0\u884c\u4e00\u4e2a journal\uff0c\u8fd9\u91cc\u7684\u53e6\u4e00\u4e2a\u8d26\u6237\u6b63\u5728\u8fd0\u884c\u5b83\u81ea\u5df1\u7684 journal\u3002\u90a3\u4e2a\u8d26\u6237\u505c\u6b62\u5b83\u7684 journal \u6216\u9000\u51fa\u767b\u5f55\u540e\uff0c\u4f60\u7684 journal \u5c31\u53ef\u4ee5\u542f\u52a8\u3002\n\nk158 = \u53e6\u4e00\u4e2a\u8d26\u6237\u7684 journal \u6b63\u5728\u8fd9\u53f0\u7535\u8111\u4e0a\u8fd0\u884c\n\nk159 = \u914d\u5bf9\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\n\nk160 = \u5b8c\u6210\n\nk161 = \u201c{ $label }\u201d\u73b0\u5728\u80fd\u8fde\u4e0a\u4f60\u7684 journal\n\nk162 = \u4e00\u53f0\u65b0\u8bbe\u5907\u73b0\u5728\u80fd\u8fde\u4e0a\u4f60\u7684 journal\n\nk163 = \u786e\u8ba4\u90a3\u53f0\u8bbe\u5907\u663e\u793a\u7684\u662f\u540c\u4e00\u4e2a\u6807\u8bb0\uff0c\u7136\u540e\u5728\u90a3\u53f0\u8bbe\u5907\u4e0a\u56de\u7b54\u3002\u4e0d\u662f\u4f60\u914d\u5bf9\u7684\uff1f\n\nk164 = \u786e\u8ba4\u90a3\u53f0\u8bbe\u5907\u663e\u793a\u7684\u662f\u540c\u4e00\u4e2a\u6807\u8bb0\uff0c\u7136\u540e\u5728\u90a3\u53f0\u8bbe\u5907\u4e0a\u56de\u7b54\u3002\u8fd9\u53f0\u8bbe\u5907\u53ef\u4ee5\u4ece\u4efb\u4f55\u5730\u65b9\u8fde\u4e0a\u4f60\u7684 journal\u3002\u4e0d\u662f\u4f60\u914d\u5bf9\u7684\uff1f\n\nk165 = \u5982\u679c solstone \u5e94\u7528\u63d0\u793a\u786e\u8ba4\uff0c\u5148\u6838\u5bf9\u5e94\u7528\u663e\u793a\u7684\u662f\u540c\u4e00\u4e2a\u6807\u8bb0\uff0c\u518d\u5728\u5e94\u7528\u4e2d\u56de\u7b54\u3002\u4e0d\u662f\u4f60\u914d\u5bf9\u7684\uff1f\n\nk166 = \u65e0\u6cd5\u89e3\u9664\u8fd9\u53f0\u8bbe\u5907\u7684\u914d\u5bf9\u3002\u91cd\u8bd5\uff0c\u6216\u5728\u8bbe\u5907\u91cc\u79fb\u9664\u5b83\u3002\n\nk167 = \u5df2\u89e3\u9664\u914d\u5bf9\u3002\u8fd9\u53f0\u8bbe\u5907\u5728\u518d\u6b21\u914d\u5bf9\u4e4b\u524d\u8fde\u4e0d\u4e0a\u4f60\u7684 journal\u3002\n\nk168 = \u89e3\u9664\u6b64\u8bbe\u5907\u7684\u914d\u5bf9\n\nk169 = \u4f60\u7684 journal \u4e0d\u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\uff0c\u6240\u4ee5\u53e6\u4e00\u53f0\u8bbe\u5907\u8fd8\u4e0d\u80fd\u76f4\u63a5\u8fde\u4e0a\u5b83\u3002\u5bf9\u4f60\u7f51\u7edc\u4e0a\u7684\u8bbe\u5907\u5f00\u653e\u4f60\u7684 journal\uff0c\u6216\u6253\u5f00\u4f60\u7684\u4e13\u7528\u7f51\u7edc\uff0c\u4ee5\u4fbf\u4ece\u4efb\u4f55\u5730\u65b9\u914d\u5bf9\u3002\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u4ecd\u7136\u53ef\u4ee5\u914d\u5bf9\u3002\n\nk170 = \u914d\u5bf9\u7801\n\nk171 = \u65e0\u6cd5\u6253\u5f00\u914d\u5bf9\n\nk172 = \u626b\u63cf\u8fd9\u4e2a\u7801\uff0c\u6216\u5728\u8981\u6dfb\u52a0\u7684\u8bbe\u5907\u4e0a\u6253\u5f00\u914d\u5bf9\u94fe\u63a5\u3002\n\nk173 = \u6b63\u5728\u6253\u5f00\u914d\u5bf9\u2026\n\nk174 = \u8fd9\u4e2a\u914d\u5bf9\u94fe\u63a5\u4ec5\u9002\u7528\u4e8e\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u3002\u94fe\u63a5\u5df2\u590d\u5236\uff0c\u5c06\u5b83\u7c98\u8d34\u5230 solstone \u5e94\u7528\u4e2d\u5373\u53ef\u914d\u5bf9\u3002\n\nk175 = \u8fd9\u4e2a\u914d\u5bf9\u94fe\u63a5\u4ec5\u9002\u7528\u4e8e\u8fd9\u53f0 PC \u4e0a\u7684 solstone \u5e94\u7528\u3002\u590d\u5236\u94fe\u63a5\uff0c\u7136\u540e\u7c98\u8d34\u5230 solstone \u5e94\u7528\u4e2d\u8fdb\u884c\u914d\u5bf9\u3002\n\nk176 = \u5907\u4efd\n\nk177 = \u8bbe\u5907\n\nk178 = \u4e3b\u9875\n\nk179 = \u5b58\u50a8\u4f4d\u7f6e\n\nk180 = \u8fd0\u884c\u72b6\u6001\n\nk181 = \u542f\u52a8\n\nk182 = \u66f4\u65b0\n\nk183 = \u5bf9\u7aef journal\n\nk184 = \u9000\u51fa journal\n\nk185 = \u6b63\u5728\u505c\u6b62\u4f60\u7684 journal\u2026\n\nk186 = \u5728\u4f60\u7684 journal \u91cc\u6253\u5f00\u4e13\u7528\u7f51\u7edc \u2192\n\nk187 = \u79fb\u9664\n\nk188 = { $name } \u4f1a\u5931\u53bb\u5bf9\u4f60\u7684 journal \u7684\u8bbf\u95ee\u6743\u9650\u3002\u4f60\u4ee5\u540e\u53ef\u4ee5\u518d\u6b21\u914d\u5bf9\u5b83\u3002\n\nk189 = \u65e0\u6cd5\u79fb\u9664\u6b64\u8bbe\u5907\n\nk190 = \u79fb\u9664 { $name }\uff1f\n\nk191 = \u91cd\u542f\n\nk192 = \u8fd0\u884c\u72b6\u6001 \u2192\n\nk193 = solstone \u5e94\u7528\n\nk194 = \u5728\u8fd9\u53f0 PC \u4e0a\u8fd0\u884c\u3002\u9ea6\u514b\u98ce\u3001\u5c4f\u5e55\u548c\u7535\u8111\u58f0\u97f3\u8fd9\u4e09\u4e2a\u6765\u6e90\u4f1a\u5404\u81ea\u4fdd\u6301\u5173\u95ed\uff0c\u76f4\u5230\u4f60\u6253\u5f00\u76f8\u5e94\u7684\u6765\u6e90\u3002\n\nk195 = \u4f60\u7684 journal\n\nk196 = \u8fd9\u6b21\u8981\u8bbe\u7f6e\u7684\u5185\u5bb9\n\nk197 = journal \u6587\u4ef6\u5939\n\nk198 = \u8fd9\u4e2a\u6587\u4ef6\u5939\u4e0e\u8fd9\u53f0 PC \u4e0a\u53e6\u4e00\u4e2a journal \u7684\u6587\u4ef6\u5939\u91cd\u53e0\u3002\u9009\u62e9\u5176\u4ed6\u6587\u4ef6\u5939\u3002\n\nk199 = \u4f60\u7684 journal \u4fdd\u5b58\u7684\u5185\u5bb9\u90fd\u7559\u5728\u8fd9\u53f0 PC \u7684\u8fd9\u4e2a\u6587\u4ef6\u5939\u91cc\u3002\n\nk200 = \u4f60\u7684 journal \u6240\u5728\u7684\u4f4d\u7f6e\n\nk201 = \u56de\u5230 { $path } \u91cc\u7684 journal\n\nk202 = \u4f60\u7684 journal\n\nk203 = \u4f4d\u4e8e\u8fd9\u53f0 PC \u4e0a\uff0c\u4fdd\u5b58\u8fdb\u5165\u5176\u4e2d\u7684\u6240\u6709\u5185\u5bb9\u3002\n\nk204 = \u6a21\u578b\u8bf7\u6c42\u7559\u5728\u8fd9\u53f0 PC \u4e0a\u3002\u7ee7\u7eed\u4f1a\u5f00\u59cb\u4e0b\u8f7d\u3002\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = \u5728\u8fd9\u53f0 PC \u4e0a\n\nk209 = \u4ece\u5907\u4efd\u6062\u590d\n\nk210 = \u4f60\u767b\u5f55\u8fd9\u53f0 PC \u540e\u81ea\u52a8\u542f\u52a8\u3002\n\nk211 = \u5f00\u59cb\u8bbe\u7f6e\n\nk212 = \u7b2c { $n } \u6b65\uff0c\u5171 8 \u6b65\n\nk213 = \u9996\u6b21\u8bbe\u7f6e\u5728\u5b8c\u6210\u524d\u505c\u6b62\u4e86\u3002\n\nk214 = \u8fd9\u53ef\u80fd\u9700\u8981\u4e00\u70b9\u65f6\u95f4\u3002\n\nk215 = \u65e0\u8bba\u4f60\u600e\u4e48\u9009\uff0c\u4f60\u7684 journal \u90fd\u7559\u5728\u8fd9\u53f0 PC \u4e0a\u3002\u8fd9\u4e2a\u9009\u9879\u53ea\u51b3\u5b9a\u5728\u54ea\u91cc\u8fdb\u884c\u601d\u8003\u3002\n\nk216 = \u601d\u8003\n\nk217 = \u5e2e\u52a9\u4f60\u7684 journal \u7406\u89e3\u5b83\u7559\u7740\u7684\u5185\u5bb9\u3002\u4f60\u53ef\u4ee5\u5728\u9996\u6b21\u8bbe\u7f6e\u65f6\u9009\u62e9\u5728\u54ea\u91cc\u8fdb\u884c\u601d\u8003\uff0c\u4e5f\u53ef\u4ee5\u7a0d\u540e\u518d\u9009\u3002\n\nk218 = \u5728\u54ea\u91cc\u8fdb\u884c\u601d\u8003\uff1f\n\nk219 = \u6b63\u5728\u8bbe\u7f6e\u4f60\u7684 journal\n\nk220 = \u5728\u6587\u4ef6\u8d44\u6e90\u7ba1\u7406\u5668\u4e2d\u663e\u793a\n\nk221 = \u767b\u5f55\u65f6\u542f\u52a8\u5931\u8d25\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value } GB\n\nk224 = { $value } KB\n\nk225 = { $value } MB\n\nk226 = { $value } TB\n\nk227 = \u542f\u52a8\n\nk228 = \u4f60\u767b\u5f55\u65f6\u542f\u52a8 journal\n\nk229 = \u542f\u52a8\n\nk230 = \u65e0\u6cd5\u8bfb\u53d6 journal \u72b6\u6001\n\nk231 = \u6b63\u5728\u8bbe\u7f6e\u6a21\u578b\n\nk232 = \u6b63\u5728\u68c0\u67e5\u8fd9\u53f0 PC\n\nk233 = \u6b63\u5728\u4e0b\u8f7d\u6a21\u578b\n\nk234 = \u6b63\u5728\u51c6\u5907\u4f60\u7684 journal\n\nk235 = \u6b63\u5728\u542f\u52a8\u4f60\u7684 journal\n\nk236 = \u505c\u6b62\n\nk237 = journal\n\nk238 = \u91cd\u8bd5\n\nk239 = \u672a\u77e5\n\nk240 = \u672a\u547d\u540d\u8bbe\u5907\n\nk241 = couldn't complete that update action. try again.\n\nk242 = \u81ea\u52a8\u68c0\u67e5\u66f4\u65b0\n\nk243 = \u5728\u540e\u53f0\u4e0b\u8f7d\u66f4\u65b0\n\nk244 = \u81ea\u52a8\u66f4\u65b0\n\nk245 = \u5f53\u6b64\u8fde\u63a5\u5141\u8bb8\u65f6\uff0cjournal \u5e94\u7528\u4f1a\u5728\u540e\u53f0\u4e0b\u8f7d\u5b83\u3002\n\nk246 = \u7248\u672c { $target } \u53ef\u7528\n\nk247 = \u518d\u6b21\u68c0\u67e5\n\nk248 = \u7acb\u5373\u68c0\u67e5\n\nk249 = \u6b63\u5728\u68c0\u67e5\u2026\n\nk250 = \u7248\u672c { $downloaded } \u5df2\u4e0b\u8f7d\u3002\u6b63\u5728\u68c0\u67e5\u662f\u5426\u6709\u66f4\u65b0\u7684\u7248\u672c\u2026\n\nk251 = \u6bcf\u5929\n\nk252 = \u5f53\u524d\u662f\u6309\u6d41\u91cf\u8ba1\u8d39\u7684\u8fde\u63a5\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk253 = \u5f53\u524d\u8fde\u63a5\u4e0d\u5141\u8bb8\u540e\u53f0\u4e0b\u8f7d\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk254 = \u5f53\u524d\u8fde\u63a5\u5904\u4e8e\u6f2b\u6e38\u72b6\u6001\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk255 = \u5c1a\u4e0d\u786e\u5b9a\u5f53\u524d\u8fde\u63a5\u662f\u5426\u5141\u8bb8\u540e\u53f0\u4e0b\u8f7d\uff0c\u56e0\u6b64\u4e0b\u8f7d\u6682\u7f13\u3002\n\nk256 = \u4e0b\u8f7d\n\nk257 = \u5728\u65b0\u7248\u672c\u4e0b\u8f7d\u5b8c\u6210\u4e4b\u524d\uff0c\u5df2\u4e0b\u8f7d\u7684 { $downloaded } \u7248\u672c\u4f1a\u4fdd\u7559\u3002\n\nk258 = \u6b63\u5728\u4e0b\u8f7d { $target }\n\nk259 = journal \u672a\u80fd\u5b8c\u6210\u68c0\u67e5\u3002\n\nk260 = journal \u672a\u80fd\u5b8c\u6210\u68c0\u67e5\u3002\u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u8fd8\u5728\u3002\n\nk261 = \u68c0\u67e5\u5931\u8d25\n\nk262 = \u4e0b\u8f7d\u6ca1\u6709\u5b8c\u6210\u3002\n\nk263 = \u4e0b\u8f7d\u6ca1\u6709\u5b8c\u6210\u3002\u5df2\u4e0b\u8f7d\u7684 { $downloaded } \u7248\u672c\u4ecd\u4f1a\u4fdd\u7559\u3002\n\nk264 = \u4e0b\u8f7d\u5931\u8d25\n\nk265 = \u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u8fd8\u5728\u3002journal \u4f1a\u5728 journal \u5e94\u7528\u4e0b\u6b21\u542f\u52a8\u65f6\u5b89\u88c5\u5b83\u3002\n\nk266 = \u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u4e0d\u518d\u53ef\u7528\u3002\u518d\u6b21\u68c0\u67e5\u66f4\u65b0\u3002\n\nk267 = \u66f4\u65b0\u6ca1\u6709\u5b8c\u6210\n\nk268 = \u66f4\u65b0\u672a\u80fd\u5f00\u59cb\u3002\u5df2\u4e0b\u8f7d\u7684\u66f4\u65b0\u8fd8\u5728\u3002\n\nk269 = \u66f4\u65b0\u6ca1\u6709\u5f00\u59cb\n\nk270 = journal { $version }\n\nk271 = \u9891\u7387\n\nk272 = \u7acb\u5373\u5b89\u88c5\n\nk273 = journal \u5e94\u7528\u6b63\u5728\u5e94\u7528\u8fd9\u9879\u66f4\u65b0\u3002\n\nk274 = \u6b63\u5728\u5b89\u88c5 { $downloaded }\n\nk275 = \u521a\u521a\n\nk276 = \u4e0a\u6b21\u68c0\u67e5 { $relative }\n\nk277 = \u6bcf\u6708\n\nk278 = \u4ece\u672a\u68c0\u67e5\u8fc7\u66f4\u65b0\n\nk279 = \u4e0d\u4f1a\u53d1\u9001\u4f7f\u7528\u6570\u636e\u3002\u68c0\u67e5\u4f1a\u83b7\u53d6\u7248\u672c\u5217\u8868\u3002\u540e\u53f0\u4e0b\u8f7d\u53ea\u5728\u4e0d\u53d7\u9650\u5236\u7684\u8fde\u63a5\u4e0a\u8fd0\u884c\u3002\n\nk280 = \u7248\u672c { $downloaded } \u5df2\u4e0b\u8f7d\u3002journal \u4f1a\u5728 journal \u5e94\u7528\u4e0b\u6b21\u542f\u52a8\u65f6\u5b89\u88c5\u5b83\u3002\n\nk281 = \u91cd\u8bd5\u68c0\u67e5\n\nk282 = \u91cd\u8bd5\u4e0b\u8f7d\n\nk283 = \u6b64\u6784\u5efa\u65e0\u6cd5\u81ea\u884c\u68c0\u67e5\u66f4\u65b0\u3002\n\nk284 = \u66f4\u65b0\u4e0d\u53ef\u7528\n\nk285 = journal \u5df2\u662f\u6700\u65b0\n\nk286 = \u6bcf\u5468\n\nk287 = \u53d1\u751f\u4e86\u4ec0\u4e48\n\nk288 = \u4f60\u7684\u8bbe\u5907\n\n",
"fr": "k0 = associer un appareil\n\nk1 = ouvrir un terminal\n\nk2 = rien n\u2019a boug\u00e9. ton journal a toujours \u00e9t\u00e9 ici.\n\nk3 = la sauvegarde prot\u00e8ge ton journal. configure-la depuis ton journal.\n\nk4 = sauvegarde\n\nk5 = solstone\n\nk6 = ton navigateur ne s\u2019est pas ouvert.\n\nk7 = cette fen\u00eatre passe \u00e0 la suite quand tu as termin\u00e9.\n\nk8 = termine la configuration dans ton navigateur\n\nk9 = annuler\n\nk10 = choisir\n\nk11 = fermer\n\nk12 = c\u2019est ton journal\n\nk13 = continuer\n\nk14 = continuer dans l\u2019app solstone\n\nk15 = copi\u00e9 \u2713\n\nk16 = copi\u00e9\n\nk17 = copier\n\nk18 = impossible de copier. s\u00e9lectionne le texte et copie-le.\n\nk19 = copier le lien d\u2019association\n\nk20 = expire dans { $time }\n\nk21 = associe un appareil pour qu\u2019il rejoigne ton journal.\n\nk22 = aucun appareil pour l\u2019instant\n\nk23 = impossible de charger tes appareils\n\nk24 = chargement des appareils\u2026\n\nk25 = d\u00e9marre le journal, puis r\u00e9essaie.\n\nk26 = ton journal n\u2019est pas en cours d\u2019ex\u00e9cution\n\nk27 = un autre journal\n\nk28 = appareils\n\nk29 = espace disque utilis\u00e9\n\nk30 = \u00e0 l\u2019arr\u00eat\n\nk31 = \u00e0 l\u2019arr\u00eat\n\nk32 = en cours d\u2019ex\u00e9cution\n\nk33 = d\u00e9marrage en cours\u2026\n\nk34 = arr\u00eat\u00e9\n\nk35 = arr\u00eat en cours\u2026\n\nk36 = t\u00e9l\u00e9charger l\u2019app solstone pour windows\n\nk37 = { $done } sur { $total }\n\nk38 = task_installed doit \u00eatre un bool\u00e9en\n\nk39 = le journal n\u2019en a pas donn\u00e9 la raison\n\nk40 = impossible d\u2019ex\u00e9cuter { \"solstone journal\" }\u00a0: { $error }\n\nk41 = ce t\u00e9l\u00e9chargement diff\u00e8re de celui affich\u00e9\n\nk42 = intention du flux inconnue\u00a0: { $intent }\n\nk43 = ce dossier n\u2019existe pas\n\nk44 = choisis o\u00f9 r\u00e9side ton journal\n\nk45 = la configuration a d\u00e9j\u00e0 commenc\u00e9 dans l\u2019app solstone. ouvre-la pour terminer.\n\nk46 = impossible de passer la configuration de l\u2019app. quitte et rouvre l\u2019app journal pour v\u00e9rifier la configuration.\n\nk47 = impossible de continuer dans l\u2019app solstone. r\u00e9essaie.\n\nk48 = l\u2019image d\u2019ic\u00f4ne n\u2019est pas une suite d\u2019octets\n\nk49 = trop d\u2019images d\u2019ic\u00f4nes\n\nk50 = aucune image d\u2019ic\u00f4ne\n\nk51 = aucune image d\u2019ic\u00f4ne\n\nk52 = aucune taille d\u2019ic\u00f4ne\n\nk53 = l\u2019image d\u2019ic\u00f4ne de { $side }\u202fpx n\u2019est pas un PNG de { $side }\u202fpx\n\nk54 = taille d\u2019ic\u00f4ne inattendue\u00a0: { $side }\n\nk55 = ce n\u2019est pas l\u2019adresse de ton journal\n\nk56 = le journal ne r\u00e9pond pas\n\nk57 = ton journal a r\u00e9pondu { $status }\n\nk58 = your journal didn't answer as expected. try again.\n\nk59 = cette marque diff\u00e8re de celle affich\u00e9e\n\nk60 = une autre action est d\u00e9j\u00e0 en cours. attends qu\u2019elle se termine, puis r\u00e9essaie.\n\nk61 = l\u2019app n\u2019ouvre pas cette page\n\nk62 = ce n\u2019est pas un lien d\u2019association\n\nk63 = param\u00e8tre on manquant\n\nk64 = impossible d\u2019enregistrer la liste de tes journaux. v\u00e9rifie le fichier de param\u00e8tres de l\u2019app et r\u00e9essaie.\n\nk65 = destination de redirection inattendue\n\nk66 = requ\u00eate inconnue\u00a0: { $command }\n\nk67 = { $method } { $path } n\u2019est pas une route du journal utilis\u00e9e par l\u2019app\n\nk68 = le moteur d\u2019ex\u00e9cution Microsoft Edge WebView2 manque sur ce PC. installe le moteur d\u2019ex\u00e9cution WebView2 de Microsoft, puis rouvre journal.\n\nk69 = cette version ne propose pas les actions de configuration natives\n\nk70 = termine la configuration dans l\u2019app solstone avant de changer de journal.\n\nk71 = couldn't check app setup status, so you can't change journals right now. close and reopen the journal app to check again. if this stays locked, contact support.\n\nk72 = JSON invalide du texte de configuration\u00a0: { $error }\n\nk73 = le parcours de configuration initiale est indisponible dans cette version\n\nk74 = impossible de lancer la configuration\u00a0: { $error }\n\nk75 = impossible de lire l\u2019\u00e9tat de configuration du journal\n\nk76 = la configuration ne s\u2019est pas termin\u00e9e\n\nk77 = la configuration ne s\u2019est pas termin\u00e9e\u00a0: { $error }\n\nk78 = windows n\u2019a pas pu ouvrir { $target }\n\nk79 = couldn't open that folder.\n\nk80 = impossible d\u2019ouvrir la liste d\u2019ouverture de session (erreur windows { $opened })\n\nk81 = couldn't open the sign-in list. try again.\n\nk82 = impossible de modifier la liste d\u2019ouverture de session (erreur windows { $result })\n\nk83 = couldn't change the sign-in list. try again.\n\nk84 = le journal n\u2019a donn\u00e9 aucun \u00e9tat\n\nk85 = sch\u00e9ma d\u2019\u00e9tat inattendu\u00a0: { $schema }\n\nk86 = impossible d\u2019enregistrer cette \u00e9tape. r\u00e9essaie.\n\nk87 = impossible d\u2019ouvrir un terminal\u00a0: { $error }\n\nk88 = choix de r\u00e9flexion inconnu\n\nk89 = la r\u00e9flexion locale est indisponible sur cet appareil\n\nk90 = l\u2019app journal n\u2019a pas pu ouvrir sa fen\u00eatre.{ \"\\u000a\" }{ $reason }\n\nk91 = the journal app couldn't open its window. restart the journal app and try again.\n\nk92 = \u00e9tat\n\nk93 = en cours d\u2019ex\u00e9cution\n\nk94 = cette app fait tourner ton journal sur ce PC. ton journal lui-m\u00eame s\u2019ouvre dans ton navigateur.\n\nk95 = ton journal en un coup d\u2019\u0153il\n\nk96 = journal trouv\u00e9\n\nk97 = derni\u00e8re activit\u00e9 { $relative }\n\nk98 = derni\u00e8re activit\u00e9 \u00e0 l\u2019instant\n\nk99 = derni\u00e8re activit\u00e9 \u00e0 l\u2019instant \u00b7 association le { $date }\n\nk100 = derni\u00e8re activit\u00e9 { $relative } \u00b7 association le { $date }\n\nk101 = derni\u00e8re activit\u00e9 inconnue\n\nk102 = derni\u00e8re activit\u00e9 inconnue \u00b7 association le { $date }\n\nk103 = ouvre un nouveau lien d\u2019association pour associer un appareil.\n\nk104 = lien d\u2019association expir\u00e9\n\nk105 = emplacement\n\nk106 = pour changer de journal, termine la configuration dans l\u2019app solstone ou passe cette \u00e9tape. tu pourras associer l\u2019app plus tard dans les appareils.\n\nk107 = passer la configuration de l\u2019app\n\nk108 = la configuration s\u2019arr\u00eate.\n\nk109 = si tu y restaures la sauvegarde de ce journal, le nouveau journal prend le relais. celui-ci cesse d\u2019effectuer des sauvegardes jusqu\u2019\u00e0 ce que tu les r\u00e9actives.\n\nk110 = autres journaux sur ce PC\n\nk111 = ils ont la m\u00eame marque. tes appareils acc\u00e8dent \u00e0 celui qui est en cours d\u2019ex\u00e9cution.\n\nk112 = le journal dans { $path } partage cette sauvegarde chiffr\u00e9e exploit\u00e9e par sol pbc. un seul journal peut l\u2019utiliser. si ce journal cesse d\u2019effectuer des sauvegardes, r\u00e9active-les dans la sauvegarde.\n\nk113 = d\u00e9marrer un nouveau journal\n\nk114 = ton journal dans { $path } s\u2019arr\u00eate et reste sur place, sans modification. tu pourras restaurer une sauvegarde dans la configuration qui s\u2019ouvre ensuite.\n\nk115 = d\u00e9marrer un nouveau journal\u202f?\n\nk116 = ton journal s\u2019arr\u00eate et reste dans son dossier, sans modification. pendant la configuration, tu peux restaurer une sauvegarde. tu peux revenir \u00e0 ce journal ici.\n\nk117 = basculer\n\nk118 = ton journal dans { $path } s\u2019arr\u00eate et reste sur place, sans modification. tu peux y revenir ici.\n\nk119 = basculer vers le journal dans { $path }\u202f?\n\nk120 = basculer vers ce journal\n\nk121 = cr\u00e9ons ton journal sur ce PC\n\nk122 = effacer le code PIN du tableau de bord\n\nk123 = tes souvenirs restent dans ton journal. le tableau de bord s\u2019ouvrira sans code PIN sur chaque appareil.\n\nk124 = effacer le code PIN\n\nk125 = impossible d\u2019effacer le code PIN du tableau de bord. r\u00e9essaie.\n\nk126 = le code PIN du tableau de bord est d\u00e9sactiv\u00e9.\n\nk127 = effacer le code PIN du tableau de bord\u202f?\n\nk128 = ton journal, pas encore configur\u00e9\n\nk129 = { $first }, { $second } \u00b7 { $words }\n\nk130 = ton\u00b7journal\n\nk131 = la marque de ton journal, indisponible pour l\u2019instant\n\nk132 = marque\u00b7indisponible\n\nk133 = t\u00e9l\u00e9chargement en cours\u2026\n\nk134 = r\u00e9pare ou r\u00e9installe l\u2019app journal, puis red\u00e9marre ton journal.\n\nk135 = fermer ton journal aux appareils de ton r\u00e9seau\u202f? tous les appareils actuellement connect\u00e9s via ton r\u00e9seau seront d\u00e9connect\u00e9s.\n\nk136 = fermer aux appareils de ton r\u00e9seau\n\nk137 = ferm\u00e9 aux appareils de ton r\u00e9seau\n\nk138 = l\u2019app solstone sur ce PC peut toujours s\u2019associer depuis ici. un autre appareil pourra aussi s\u2019associer une fois ton r\u00e9seau priv\u00e9 activ\u00e9. pour associer un t\u00e9l\u00e9phone ou un autre ordinateur par ton propre r\u00e9seau, ouvre-lui ton journal.\n\nk139 = l\u2019app solstone sur ce PC peut toujours s\u2019associer depuis ici. un autre appareil pourra aussi s\u2019associer une fois ton r\u00e9seau priv\u00e9 activ\u00e9. pour associer un t\u00e9l\u00e9phone ou un autre ordinateur par ton propre r\u00e9seau, ouvre-lui ton journal. windows peut alors te demander si journal peut utiliser le r\u00e9seau. sur un compte standard, cette autorisation doit venir d\u2019un administrateur.\n\nk140 = impossible de modifier l\u2019acc\u00e8s \u00e0 ton journal pour les appareils de ton r\u00e9seau. r\u00e9essaie.\n\nk141 = couldn't check whether your journal is open to devices on your network.\n\nk142 = les appareils ne peuvent pas joindre ton journal pour l\u2019instant.\n\nk143 = ouvert aux appareils de ton r\u00e9seau\n\nk144 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e.\n\nk145 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e. si windows n\u2019a rien demand\u00e9 et qu\u2019un appareil ne peut toujours pas acc\u00e9der \u00e0 ton journal, un choix pr\u00e9c\u00e9dent dans windows bloque peut-\u00eatre journal. un administrateur peut l\u2019autoriser dans S\u00e9curit\u00e9 Windows, sous Pare-feu et protection du r\u00e9seau \u203a Autoriser une application via le pare-feu.\n\nk146 = ouvrir aux appareils de ton r\u00e9seau\n\nk147 = les appareils sur le m\u00eame r\u00e9seau peuvent s\u2019associer directement \u00e0 ton journal.\n\nk148 = les appareils sur le m\u00eame r\u00e9seau peuvent s\u2019associer directement \u00e0 ton journal. si windows n\u2019a rien demand\u00e9 et qu\u2019un appareil ne peut toujours pas acc\u00e9der \u00e0 ton journal, un choix pr\u00e9c\u00e9dent dans windows bloque peut-\u00eatre journal. un administrateur peut l\u2019autoriser dans S\u00e9curit\u00e9 Windows, sous Pare-feu et protection du r\u00e9seau \u203a Autoriser une application via le pare-feu.\n\nk149 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e. il se ferme \u00e0 ces appareils quand tu d\u00e9sactives cette option dans agents, dans ton journal.\n\nk150 = ton journal reste ouvert aux appareils de ton r\u00e9seau tant que l\u2019option \"agents sur ton r\u00e9seau\" est activ\u00e9e. il se ferme \u00e0 ces appareils quand tu d\u00e9sactives cette option dans agents, dans ton journal. si windows n\u2019a rien demand\u00e9 et qu\u2019un appareil ne peut toujours pas acc\u00e9der \u00e0 ton journal, un choix pr\u00e9c\u00e9dent dans windows bloque peut-\u00eatre journal. un administrateur peut l\u2019autoriser dans S\u00e9curit\u00e9 Windows, sous Pare-feu et protection du r\u00e9seau \u203a Autoriser une application via le pare-feu.\n\nk151 = jamais connect\u00e9\n\nk152 = jamais connect\u00e9 \u00b7 association le { $date }\n\nk153 = ouvrir la sauvegarde\n\nk154 = ouvrir la page de configuration\n\nk155 = ouvrir un nouveau lien d\u2019association\n\nk156 = ouvrir ton journal\n\nk157 = un seul journal peut tourner \u00e0 la fois sur un ordinateur. ici, un autre compte fait tourner le sien. le tien pourra d\u00e9marrer quand ce compte arr\u00eatera son journal ou fermera sa session.\n\nk158 = le journal d\u2019un autre compte est en cours d\u2019ex\u00e9cution sur cet ordinateur\n\nk159 = associer l\u2019app solstone sur ce PC\n\nk160 = termin\u00e9\n\nk161 = \"{ $label }\" peut maintenant acc\u00e9der \u00e0 ton journal\n\nk162 = un nouvel appareil peut maintenant joindre ton journal\n\nk163 = sur cet appareil, v\u00e9rifie qu\u2019il affiche la m\u00eame marque, puis r\u00e9ponds-y. tu ne l\u2019as pas associ\u00e9\u202f?\n\nk164 = sur cet appareil, v\u00e9rifie qu\u2019il affiche la m\u00eame marque, puis r\u00e9ponds-y. il peut joindre ton journal de n\u2019importe o\u00f9. tu ne l\u2019as pas associ\u00e9\u202f?\n\nk165 = si l\u2019app solstone te le demande, v\u00e9rifie qu\u2019elle affiche la m\u00eame marque, puis r\u00e9ponds dans l\u2019app. tu ne l\u2019as pas associ\u00e9e\u202f?\n\nk166 = impossible de dissocier cet appareil. r\u00e9essaie ou retire-le dans la section appareils.\n\nk167 = appareil dissoci\u00e9. il ne peut plus joindre ton journal tant qu\u2019il n\u2019est pas de nouveau associ\u00e9.\n\nk168 = dissocier cet appareil\n\nk169 = ton journal est ferm\u00e9 aux appareils de ton r\u00e9seau. aucun autre appareil ne peut encore y acc\u00e9der directement. ouvre ton journal aux appareils de ton r\u00e9seau ou active ton r\u00e9seau priv\u00e9 pour associer un appareil de n\u2019importe o\u00f9. l\u2019app solstone sur ce PC peut toujours s\u2019associer.\n\nk170 = code d\u2019association\n\nk171 = impossible d\u2019ouvrir l\u2019association\n\nk172 = scanne ce code ou ouvre le lien d\u2019association sur l\u2019appareil que tu veux ajouter.\n\nk173 = ouverture de l\u2019association en cours\u2026\n\nk174 = ce lien d\u2019association fonctionne uniquement pour l\u2019app solstone sur ce PC. le lien est copi\u00e9. colle-le dans l\u2019app solstone pour l\u2019associer.\n\nk175 = ce lien d\u2019association fonctionne uniquement pour l\u2019app solstone sur ce PC. copie-le, puis colle-le dans l\u2019app solstone pour l\u2019associer.\n\nk176 = sauvegarde\n\nk177 = appareils\n\nk178 = accueil\n\nk179 = emplacement\n\nk180 = \u00e9tat d\u2019ex\u00e9cution\n\nk181 = d\u00e9marrage\n\nk182 = mises \u00e0 jour\n\nk183 = autres journaux\n\nk184 = quitter journal\n\nk185 = arr\u00eat de ton journal en cours\u2026\n\nk186 = active ton r\u00e9seau priv\u00e9 dans ton journal \u2192\n\nk187 = retirer\n\nk188 = { $name } perd l\u2019acc\u00e8s \u00e0 ton journal. tu pourras l\u2019associer de nouveau plus tard.\n\nk189 = impossible de retirer cet appareil\n\nk190 = retirer { $name }\u202f?\n\nk191 = red\u00e9marrer\n\nk192 = \u00e9tat d\u2019ex\u00e9cution \u2192\n\nk193 = l\u2019app solstone\n\nk194 = fonctionne sur ce PC. ton micro, ton \u00e9cran et le son de ton ordinateur restent chacun d\u00e9sactiv\u00e9s jusqu\u2019\u00e0 ce que tu les actives.\n\nk195 = ton journal\n\nk196 = ce que cette configuration met en place\n\nk197 = dossier du journal\n\nk198 = ce dossier chevauche un autre journal sur ce PC. choisis un autre dossier.\n\nk199 = tout ce que garde ton journal reste dans ce dossier sur ce PC.\n\nk200 = o\u00f9 se trouve ton journal\n\nk201 = revenir au journal dans { $path }\n\nk202 = ton journal\n\nk203 = r\u00e9side sur ce PC et garde tout ce qui y entre.\n\nk204 = les requ\u00eates au mod\u00e8le restent sur ce PC. le bouton \"continuer\" lance le t\u00e9l\u00e9chargement.\n\nk205 = your journal uses this in summaries and transcripts, and to tell which voice is yours. you can change it anytime in settings.\n\nk206 = your name\n\nk207 = first name, or what you go by\n\nk208 = sur ce PC\n\nk209 = restaurer depuis une sauvegarde\n\nk210 = d\u00e9marre automatiquement \u00e0 l\u2019ouverture de ta session sur ce PC.\n\nk211 = commencer la configuration\n\nk212 = \u00e9tape { $n } sur 8\n\nk213 = la configuration s\u2019est arr\u00eat\u00e9e avant la fin.\n\nk214 = \u00e7a peut prendre une minute.\n\nk215 = ton journal reste sur ce PC quel que soit ton choix. tu d\u00e9cides seulement o\u00f9 se fait la r\u00e9flexion.\n\nk216 = r\u00e9flexion\n\nk217 = aide ton journal \u00e0 comprendre ce qu\u2019il garde. tu choisis o\u00f9 elle se fait pendant la configuration ou plus tard.\n\nk218 = o\u00f9 se passe la r\u00e9flexion\u202f?\n\nk219 = configuration de ton journal en cours\n\nk220 = afficher dans l\u2019Explorateur de fichiers\n\nk221 = lancement \u00e0 l\u2019ouverture de session \u00e9chou\u00e9\n\nk222 = { $i18nCategory ->\n    [one] { NUMBER($quantity, useGrouping: 0) } byte\n   *[other] { NUMBER($quantity, useGrouping: 0) } bytes\n}\n\nk223 = { $value }\u202fGo\n\nk224 = { $value }\u202fko\n\nk225 = { $value }\u202fMo\n\nk226 = { $value }\u202fTo\n\nk227 = d\u00e9marrer\n\nk228 = d\u00e9marrer le journal \u00e0 l\u2019ouverture de ta session\n\nk229 = d\u00e9marrage\n\nk230 = impossible de lire l\u2019\u00e9tat du journal\n\nk231 = configuration du mod\u00e8le en cours\n\nk232 = v\u00e9rification de ce PC en cours\n\nk233 = t\u00e9l\u00e9chargement des mod\u00e8les en cours\n\nk234 = pr\u00e9paration de ton journal en cours\n\nk235 = d\u00e9marrage de ton journal en cours\n\nk236 = arr\u00eater\n\nk237 = journal\n\nk238 = r\u00e9essayer\n\nk239 = inconnu\n\nk240 = appareil sans nom\n\nk241 = couldn't complete that update action. try again.\n\nk242 = v\u00e9rifier les mises \u00e0 jour automatiquement\n\nk243 = t\u00e9l\u00e9charger les mises \u00e0 jour en arri\u00e8re-plan\n\nk244 = mises \u00e0 jour automatiques\n\nk245 = l\u2019app journal la t\u00e9l\u00e9chargera en arri\u00e8re-plan quand cette connexion le permettra.\n\nk246 = la version { $target } est disponible\n\nk247 = v\u00e9rifier de nouveau\n\nk248 = v\u00e9rifier maintenant\n\nk249 = v\u00e9rification en cours\u2026\n\nk250 = la version { $downloaded } a \u00e9t\u00e9 t\u00e9l\u00e9charg\u00e9e. recherche d\u2019une version plus r\u00e9cente\u2026\n\nk251 = tous les jours\n\nk252 = le t\u00e9l\u00e9chargement attend, car cette connexion est limit\u00e9e.\n\nk253 = le t\u00e9l\u00e9chargement attend, car cette connexion ne permet pas de t\u00e9l\u00e9charger en arri\u00e8re-plan.\n\nk254 = le t\u00e9l\u00e9chargement attend, car cette connexion est en itin\u00e9rance.\n\nk255 = le t\u00e9l\u00e9chargement attend, car on ne sait pas si cette connexion permet de t\u00e9l\u00e9charger en arri\u00e8re-plan.\n\nk256 = t\u00e9l\u00e9charger\n\nk257 = la version { $downloaded } reste t\u00e9l\u00e9charg\u00e9e jusqu\u2019\u00e0 la fin du nouveau t\u00e9l\u00e9chargement.\n\nk258 = t\u00e9l\u00e9chargement de { $target } en cours\n\nk259 = le journal n\u2019a pas pu terminer la v\u00e9rification.\n\nk260 = le journal n\u2019a pas pu terminer la v\u00e9rification. la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e est toujours l\u00e0.\n\nk261 = la v\u00e9rification a \u00e9chou\u00e9\n\nk262 = le t\u00e9l\u00e9chargement ne s\u2019est pas termin\u00e9.\n\nk263 = le t\u00e9l\u00e9chargement ne s\u2019est pas termin\u00e9. la version { $downloaded } reste t\u00e9l\u00e9charg\u00e9e.\n\nk264 = le t\u00e9l\u00e9chargement a \u00e9chou\u00e9\n\nk265 = la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e est toujours l\u00e0. le journal l\u2019installera au prochain d\u00e9marrage de l\u2019app journal.\n\nk266 = la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e n\u2019est plus disponible. recherche de nouveau une mise \u00e0 jour.\n\nk267 = la mise \u00e0 jour ne s\u2019est pas termin\u00e9e\n\nk268 = la mise \u00e0 jour n\u2019a pas pu d\u00e9marrer. la mise \u00e0 jour t\u00e9l\u00e9charg\u00e9e est toujours l\u00e0.\n\nk269 = la mise \u00e0 jour n\u2019a pas d\u00e9marr\u00e9\n\nk270 = journal { $version }\n\nk271 = fr\u00e9quence\n\nk272 = installer maintenant\n\nk273 = l\u2019app journal applique la mise \u00e0 jour.\n\nk274 = installation de { $downloaded } en cours\n\nk275 = \u00e0 l\u2019instant\n\nk276 = derni\u00e8re v\u00e9rification { $relative }\n\nk277 = chaque mois\n\nk278 = jamais de v\u00e9rification des mises \u00e0 jour\n\nk279 = aucune donn\u00e9e d\u2019utilisation n\u2019est envoy\u00e9e. une v\u00e9rification r\u00e9cup\u00e8re la liste des versions. le t\u00e9l\u00e9chargement en arri\u00e8re-plan ne se fait que sur une connexion sans restriction.\n\nk280 = la version { $downloaded } a \u00e9t\u00e9 t\u00e9l\u00e9charg\u00e9e. le journal l\u2019installera au prochain d\u00e9marrage de l\u2019app journal.\n\nk281 = relancer la v\u00e9rification\n\nk282 = relancer le t\u00e9l\u00e9chargement\n\nk283 = cette version ne peut pas rechercher les mises \u00e0 jour toute seule.\n\nk284 = les mises \u00e0 jour sont indisponibles\n\nk285 = le journal est \u00e0 jour\n\nk286 = toutes les semaines\n\nk287 = ce qui s\u2019est pass\u00e9\n\nk288 = tes appareils\n\n",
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
  "journal.windows.error.download.changed": {
    resourceKey: "k41",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.flow.intent": {
    resourceKey: "k42",
    formatIntent: "text",
    arguments: [
      { name: "intent", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.folder.missing": {
    resourceKey: "k43",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.folder.required": {
    resourceKey: "k44",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.handoff.claimed": {
    resourceKey: "k45",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.handoff.dismiss": {
    resourceKey: "k46",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.handoff.failed": {
    resourceKey: "k47",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.bytes": {
    resourceKey: "k48",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.count": {
    resourceKey: "k49",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.empty": {
    resourceKey: "k50",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.no.image": {
    resourceKey: "k51",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.no.size": {
    resourceKey: "k52",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.icon.png": {
    resourceKey: "k53",
    formatIntent: "text",
    arguments: [
      { name: "side", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.icon.size": {
    resourceKey: "k54",
    formatIntent: "text",
    arguments: [
      { name: "side", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.journal.address": {
    resourceKey: "k55",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.journal.offline": {
    resourceKey: "k56",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.journal.response": {
    resourceKey: "k57",
    formatIntent: "text",
    arguments: [
      { name: "status", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.journal.unexpected": {
    resourceKey: "k58",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.mark.changed": {
    resourceKey: "k59",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.operation.busy": {
    resourceKey: "k60",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.page.unsupported": {
    resourceKey: "k61",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.pairing.link": {
    resourceKey: "k62",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.parameter.missing": {
    resourceKey: "k63",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.prefs.unreadable": {
    resourceKey: "k64",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.redirect": {
    resourceKey: "k65",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.request.unknown": {
    resourceKey: "k66",
    formatIntent: "text",
    arguments: [
      { name: "command", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.route.unknown": {
    resourceKey: "k67",
    formatIntent: "text",
    arguments: [
      { name: "method", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.runtime.missing": {
    resourceKey: "k68",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.actions": {
    resourceKey: "k69",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.continuation": {
    resourceKey: "k70",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.continuation.unreadable": {
    resourceKey: "k71",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.copy": {
    resourceKey: "k72",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.setup.sequence": {
    resourceKey: "k73",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.start": {
    resourceKey: "k74",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.setup.state": {
    resourceKey: "k75",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.unfinished": {
    resourceKey: "k76",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.setup.wait": {
    resourceKey: "k77",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.shell.open": {
    resourceKey: "k78",
    formatIntent: "text",
    arguments: [
      { name: "target", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.shell.open.failed": {
    resourceKey: "k79",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.signin.open": {
    resourceKey: "k80",
    formatIntent: "text",
    arguments: [
      { name: "opened", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.signin.open.failed": {
    resourceKey: "k81",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.signin.write": {
    resourceKey: "k82",
    formatIntent: "text",
    arguments: [
      { name: "result", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.signin.write.failed": {
    resourceKey: "k83",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.status.missing": {
    resourceKey: "k84",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.status.schema": {
    resourceKey: "k85",
    formatIntent: "text",
    arguments: [
      { name: "schema", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.step.save": {
    resourceKey: "k86",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.terminal.open": {
    resourceKey: "k87",
    formatIntent: "text",
    arguments: [
      { name: "error", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.thinking.choice": {
    resourceKey: "k88",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.thinking.unavailable": {
    resourceKey: "k89",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.error.window.open": {
    resourceKey: "k90",
    formatIntent: "text",
    arguments: [
      { name: "reason", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.error.window.open.generic": {
    resourceKey: "k91",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.health": {
    resourceKey: "k92",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.healthy": {
    resourceKey: "k93",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.home.line": {
    resourceKey: "k94",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.home.title": {
    resourceKey: "k95",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.journal.found": {
    resourceKey: "k96",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.last.seen": {
    resourceKey: "k97",
    formatIntent: "text",
    arguments: [
      { name: "relative", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.last.seen.just.now": {
    resourceKey: "k98",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.last.seen.just.now.paired": {
    resourceKey: "k99",
    formatIntent: "text",
    arguments: [
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.last.seen.paired": {
    resourceKey: "k100",
    formatIntent: "text",
    arguments: [
      { name: "relative", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.last.seen.unknown": {
    resourceKey: "k101",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.last.seen.unknown.paired": {
    resourceKey: "k102",
    formatIntent: "text",
    arguments: [
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.link.expired.body": {
    resourceKey: "k103",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.link.expired.title": {
    resourceKey: "k104",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location": {
    resourceKey: "k105",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.handoff.choice": {
    resourceKey: "k106",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.handoff.dismiss": {
    resourceKey: "k107",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.leave.setup.confirm": {
    resourceKey: "k108",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.new.journal.hosted.share": {
    resourceKey: "k109",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.other.journals": {
    resourceKey: "k110",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.same.mark": {
    resourceKey: "k111",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.shared.hosted": {
    resourceKey: "k112",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.start.new.journal": {
    resourceKey: "k113",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.start.new.journal.confirm": {
    resourceKey: "k114",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.start.new.journal.confirm.title": {
    resourceKey: "k115",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.start.new.journal.help": {
    resourceKey: "k116",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.switch.button": {
    resourceKey: "k117",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.switch.confirm": {
    resourceKey: "k118",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.switch.confirm.title": {
    resourceKey: "k119",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.location.switch.to.journal": {
    resourceKey: "k120",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.location.title": {
    resourceKey: "k121",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.action": {
    resourceKey: "k122",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.body": {
    resourceKey: "k123",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.clear": {
    resourceKey: "k124",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.failed": {
    resourceKey: "k125",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.off": {
    resourceKey: "k126",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.lock.title": {
    resourceKey: "k127",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.empty.name": {
    resourceKey: "k128",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.name": {
    resourceKey: "k129",
    formatIntent: "text",
    arguments: [
      { name: "first", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "second", type: "string", min: null, max: null, numericStyle: "ungrouped" },
      { name: "words", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.mark.placeholder.words": {
    resourceKey: "k130",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.unavailable.name": {
    resourceKey: "k131",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.mark.unavailable.words": {
    resourceKey: "k132",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.models.downloading": {
    resourceKey: "k133",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.models.missing": {
    resourceKey: "k134",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.close.confirm": {
    resourceKey: "k135",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.close.cta": {
    resourceKey: "k136",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.closed": {
    resourceKey: "k137",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.closed.help": {
    resourceKey: "k138",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.closed.help.windows": {
    resourceKey: "k139",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.failed": {
    resourceKey: "k140",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.load.failed": {
    resourceKey: "k141",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.not.reachable": {
    resourceKey: "k142",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open": {
    resourceKey: "k143",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.agents": {
    resourceKey: "k144",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.agents.windows": {
    resourceKey: "k145",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.cta": {
    resourceKey: "k146",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.direct": {
    resourceKey: "k147",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.direct.windows": {
    resourceKey: "k148",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.until": {
    resourceKey: "k149",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.network.open.until.windows": {
    resourceKey: "k150",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.never.connected": {
    resourceKey: "k151",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.never.connected.paired": {
    resourceKey: "k152",
    formatIntent: "text",
    arguments: [
      { name: "date", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.open.backup": {
    resourceKey: "k153",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.browser": {
    resourceKey: "k154",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.fresh.link": {
    resourceKey: "k155",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.open.journal": {
    resourceKey: "k156",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.other.account.body": {
    resourceKey: "k157",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.other.account.title": {
    resourceKey: "k158",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pair.this.pc": {
    resourceKey: "k159",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.done": {
    resourceKey: "k160",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.heading": {
    resourceKey: "k161",
    formatIntent: "text",
    arguments: [
      { name: "label", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.paired.heading.unnamed": {
    resourceKey: "k162",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.note": {
    resourceKey: "k163",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.note.anywhere": {
    resourceKey: "k164",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.note.this.pc": {
    resourceKey: "k165",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.remove.failed": {
    resourceKey: "k166",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.removed": {
    resourceKey: "k167",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.paired.unpair": {
    resourceKey: "k168",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.closed": {
    resourceKey: "k169",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.code": {
    resourceKey: "k170",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.failed.title": {
    resourceKey: "k171",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.instructions": {
    resourceKey: "k172",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.opening": {
    resourceKey: "k173",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.this.pc": {
    resourceKey: "k174",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.pairing.this.pc.copy": {
    resourceKey: "k175",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.backup": {
    resourceKey: "k176",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.devices": {
    resourceKey: "k177",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.home": {
    resourceKey: "k178",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.journal": {
    resourceKey: "k179",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.run": {
    resourceKey: "k180",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.startup": {
    resourceKey: "k181",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.panes.updates": {
    resourceKey: "k182",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.peer.journals": {
    resourceKey: "k183",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.quit": {
    resourceKey: "k184",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.quitting": {
    resourceKey: "k185",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.relay.setup": {
    resourceKey: "k186",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.remove": {
    resourceKey: "k187",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.remove.body": {
    resourceKey: "k188",
    formatIntent: "text",
    arguments: [
      { name: "name", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.remove.failed": {
    resourceKey: "k189",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.remove.title": {
    resourceKey: "k190",
    formatIntent: "text",
    arguments: [
      { name: "name", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.restart": {
    resourceKey: "k191",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.run.state.link": {
    resourceKey: "k192",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.app.term": {
    resourceKey: "k193",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.app.text": {
    resourceKey: "k194",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.band": {
    resourceKey: "k195",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.fits.title": {
    resourceKey: "k196",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.label": {
    resourceKey: "k197",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.overlaps": {
    resourceKey: "k198",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.text": {
    resourceKey: "k199",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.folder.title": {
    resourceKey: "k200",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.go.back.to.journal": {
    resourceKey: "k201",
    formatIntent: "text",
    arguments: [
      { name: "path", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.setup.journal.term": {
    resourceKey: "k202",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.journal.text": {
    resourceKey: "k203",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.local.desc": {
    resourceKey: "k204",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.help": {
    resourceKey: "k205",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.label": {
    resourceKey: "k206",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.name.placeholder": {
    resourceKey: "k207",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.on.this.pc": {
    resourceKey: "k208",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.restore.from.backup": {
    resourceKey: "k209",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.sign.in": {
    resourceKey: "k210",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.start": {
    resourceKey: "k211",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.step": {
    resourceKey: "k212",
    formatIntent: "text",
    arguments: [
      { name: "n", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.setup.stopped": {
    resourceKey: "k213",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.subtitle": {
    resourceKey: "k214",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.lead": {
    resourceKey: "k215",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.term": {
    resourceKey: "k216",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.text": {
    resourceKey: "k217",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.thinking.title": {
    resourceKey: "k218",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.setup.title": {
    resourceKey: "k219",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.show.in.explorer": {
    resourceKey: "k220",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.signin.failed": {
    resourceKey: "k221",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.size.bytes": {
    resourceKey: "k222",
    formatIntent: "cardinal",
    selectorVar: "quantity",
    arguments: [
      { name: "quantity", type: "cardinal", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.gb": {
    resourceKey: "k223",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.kb": {
    resourceKey: "k224",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.mb": {
    resourceKey: "k225",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.size.tb": {
    resourceKey: "k226",
    formatIntent: "text",
    arguments: [
      { name: "value", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.start": {
    resourceKey: "k227",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.start.at.sign.in": {
    resourceKey: "k228",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.startup.title": {
    resourceKey: "k229",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.status.failed": {
    resourceKey: "k230",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.brain": {
    resourceKey: "k231",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.doctor": {
    resourceKey: "k232",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.install.models": {
    resourceKey: "k233",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.journal": {
    resourceKey: "k234",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.steps.service": {
    resourceKey: "k235",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.stop": {
    resourceKey: "k236",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.title": {
    resourceKey: "k237",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.try.again": {
    resourceKey: "k238",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.unknown": {
    resourceKey: "k239",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.unnamed.device": {
    resourceKey: "k240",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.action.failed": {
    resourceKey: "k241",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.auto.check": {
    resourceKey: "k242",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.auto.download": {
    resourceKey: "k243",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.automatic": {
    resourceKey: "k244",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.available.subtitle": {
    resourceKey: "k245",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.available.title": {
    resourceKey: "k246",
    formatIntent: "text",
    arguments: [
      { name: "target", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.check.again": {
    resourceKey: "k247",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.check.now": {
    resourceKey: "k248",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.checking": {
    resourceKey: "k249",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.checking.with.downloaded": {
    resourceKey: "k250",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.day": {
    resourceKey: "k251",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.metered": {
    resourceKey: "k252",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.restricted": {
    resourceKey: "k253",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.roaming": {
    resourceKey: "k254",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.deferral.unknown": {
    resourceKey: "k255",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.download": {
    resourceKey: "k256",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.downloading.retains.downloaded": {
    resourceKey: "k257",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.downloading.title": {
    resourceKey: "k258",
    formatIntent: "text",
    arguments: [
      { name: "target", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.failure.check.body": {
    resourceKey: "k259",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.check.retained.body": {
    resourceKey: "k260",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.check.title": {
    resourceKey: "k261",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.download.body": {
    resourceKey: "k262",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.download.retained.body": {
    resourceKey: "k263",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.failure.download.title": {
    resourceKey: "k264",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.install.body": {
    resourceKey: "k265",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.install.missing": {
    resourceKey: "k266",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.install.title": {
    resourceKey: "k267",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.stop.body": {
    resourceKey: "k268",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.failure.stop.title": {
    resourceKey: "k269",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.header": {
    resourceKey: "k270",
    formatIntent: "text",
    arguments: [
      { name: "version", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.how.often": {
    resourceKey: "k271",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.install": {
    resourceKey: "k272",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.installing.subtitle": {
    resourceKey: "k273",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.installing.title": {
    resourceKey: "k274",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.just.now": {
    resourceKey: "k275",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.last.checked": {
    resourceKey: "k276",
    formatIntent: "text",
    arguments: [
      { name: "relative", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.month": {
    resourceKey: "k277",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.never.checked": {
    resourceKey: "k278",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.privacy": {
    resourceKey: "k279",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.ready.title": {
    resourceKey: "k280",
    formatIntent: "text",
    arguments: [
      { name: "downloaded", type: "string", min: null, max: null, numericStyle: "ungrouped" },
    ],
  },
  "journal.windows.updates.retry.check": {
    resourceKey: "k281",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.retry.download": {
    resourceKey: "k282",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.unavailable.subtitle": {
    resourceKey: "k283",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.unavailable.title": {
    resourceKey: "k284",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.up.to.date": {
    resourceKey: "k285",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.updates.week": {
    resourceKey: "k286",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.what.happened": {
    resourceKey: "k287",
    formatIntent: "text",
    arguments: [
    ],
  },
  "journal.windows.your.devices": {
    resourceKey: "k288",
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
