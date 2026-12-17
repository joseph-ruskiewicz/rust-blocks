import Prism from "./prism.js";

const style = document.createElement("style");
style.textContent = `
.tb-syntax .tb-operator,.tb-syntax .tb-punctuation {color:var(--cb-punctuation, #b2c6d2)}
.tb-syntax .tb-inserted,.tb-syntax .tb-value,.tb-syntax .tb-symbol {color:var(--cb-string, #ade6ac)}
.tb-syntax .tb-deleted,.tb-syntax .tb-important,.tb-syntax .tb-regex {color:var(--cb-keyword, #ff99ae)}
.tb-syntax .tb-comment,.tb-syntax .tb-doctype {color:var(--cb-comment, #a1b2bc)}
.tb-syntax .tb-keyword,.tb-syntax .tb-atrule,.tb-syntax .tb-tag,.tb-syntax .tb-title {color:var(--cb-keyword, #ff99ae)}
.tb-syntax .tb-string,.tb-syntax .tb-char,.tb-syntax .tb-attr-value,.tb-syntax .tb-selector {color:var(--cb-string, #ade6ac)}
.tb-syntax .tb-function,.tb-syntax .tb-macro,.tb-syntax .tb-attr-name {color:var(--cb-function, #cbb4ff)}
.tb-syntax .tb-number,.tb-syntax .tb-boolean,.tb-syntax .tb-constant {color:var(--cb-number, #ffbf85)}
.tb-syntax .tb-class-name,.tb-syntax .tb-builtin,.tb-syntax .tb-property,.tb-syntax .tb-key,.tb-syntax .tb-variable,.tb-syntax .tb-url {color:var(--cb-type, #85dbff)}
`;
document.head.append(style);

// Build text nodes so copying preserves the exact input, including nonbreaking spaces.
function append(parent, tokens) {
  for (const token of tokens) {
    if (typeof token === "string") {
      parent.append(token);
    } else {
      const span = document.createElement("span");
      span.className = [token.type].concat(token.alias || []).map(name => "tb-" + name).join(" ");
      if (typeof token.content === "string") span.textContent = token.content;
      else append(span, token.content);
      parent.append(span);
    }
  }
}

export function highlight(element, source, language) {
  // Shell grammars don't know the Topcoat executables or their subcommands.
  const grammar = language === "sh" ? {
    "cli-command": {pattern: /^(?:topcoat-blocks|topcoat|cargo|curl|cd|git)\b/m, alias: "function"},
    "cli-action": {pattern: /\b(?:add|install|remove|update|new|ui|skills|template|bundle|dev|run)\b/, alias: "keyword"},
    "cli-flag": {pattern: /(^|\s)--?[\w-]+/, lookbehind: true, alias: "constant"},
    ...Prism.languages.bash,
  } : Prism.languages[language];
  if (!grammar) {
    element.textContent = source;
    return;
  }
  const fragment = document.createDocumentFragment();
  // Embedded languages such as PHP and JSX use Prism's tokenization hooks.
  const env = { code: source, grammar, language };
  Prism.hooks.run("before-tokenize", env);
  env.tokens = Prism.tokenize(env.code, env.grammar);
  Prism.hooks.run("after-tokenize", env);
  append(fragment, env.tokens);
  element.classList.add("tb-syntax");
  element.replaceChildren(fragment);
}
