import Prism from "./prism.js";

const style = document.createElement("style");
style.textContent = `
.tb-syntax .tb-operator,.tb-syntax .tb-punctuation {color:#b2c6d2}
.tb-syntax .tb-inserted,.tb-syntax .tb-value,.tb-syntax .tb-symbol {color:#ade6ac}
.tb-syntax .tb-deleted,.tb-syntax .tb-important,.tb-syntax .tb-regex {color:#ff99ae}
.tb-syntax .tb-comment,.tb-syntax .tb-doctype {color:#a1b2bc}
.tb-syntax .tb-keyword,.tb-syntax .tb-atrule,.tb-syntax .tb-tag,.tb-syntax .tb-title {color:#ff99ae}
.tb-syntax .tb-string,.tb-syntax .tb-char,.tb-syntax .tb-attr-value,.tb-syntax .tb-selector {color:#ade6ac}
.tb-syntax .tb-function,.tb-syntax .tb-macro,.tb-syntax .tb-attr-name {color:#cbb4ff}
.tb-syntax .tb-number,.tb-syntax .tb-boolean,.tb-syntax .tb-constant {color:#ffbf85}
.tb-syntax .tb-class-name,.tb-syntax .tb-builtin,.tb-syntax .tb-property,.tb-syntax .tb-key,.tb-syntax .tb-variable,.tb-syntax .tb-url {color:#85dbff}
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
  const grammar = Prism.languages[language];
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
