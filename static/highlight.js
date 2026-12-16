import Prism from "./prism.js";

const style = document.createElement("style");
style.textContent = `
.rb-syntax .rb-operator,.rb-syntax .rb-punctuation {color:#b2c6d2}
.rb-syntax .rb-inserted,.rb-syntax .rb-value,.rb-syntax .rb-symbol {color:#ade6ac}
.rb-syntax .rb-deleted,.rb-syntax .rb-important,.rb-syntax .rb-regex {color:#ff99ae}
.rb-syntax .rb-comment,.rb-syntax .rb-doctype {color:#a1b2bc}
.rb-syntax .rb-keyword,.rb-syntax .rb-atrule,.rb-syntax .rb-tag,.rb-syntax .rb-title {color:#ff99ae}
.rb-syntax .rb-string,.rb-syntax .rb-char,.rb-syntax .rb-attr-value,.rb-syntax .rb-selector {color:#ade6ac}
.rb-syntax .rb-function,.rb-syntax .rb-macro,.rb-syntax .rb-attr-name {color:#cbb4ff}
.rb-syntax .rb-number,.rb-syntax .rb-boolean,.rb-syntax .rb-constant {color:#ffbf85}
.rb-syntax .rb-class-name,.rb-syntax .rb-builtin,.rb-syntax .rb-property,.rb-syntax .rb-key,.rb-syntax .rb-variable,.rb-syntax .rb-url {color:#85dbff}
`;
document.head.append(style);

// Build text nodes so copying preserves the exact input, including nonbreaking spaces.
function append(parent, tokens) {
  for (const token of tokens) {
    if (typeof token === "string") {
      parent.append(token);
    } else {
      const span = document.createElement("span");
      span.className = [token.type].concat(token.alias || []).map(name => "rb-" + name).join(" ");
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
  element.classList.add("rb-syntax");
  element.replaceChildren(fragment);
}
