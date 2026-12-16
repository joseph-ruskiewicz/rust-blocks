document.querySelectorAll("form.tfm").forEach((form) => {
  const $ = (s) => form.querySelector(s),
    all = (s) => Array.from(form.querySelectorAll(s));
  const steps = all("fieldset"),
    fields = all(".tfm-field"),
    last = steps.length - 1,
    submit = $("[type=submit]"),
    status = $("[role=status]"),
    back = $("[data-back]");
  let index = 0,
    done = false;
  function collect() {
    const values = Object.create(null);
    for (const field of fields) {
      const { parent, value, key } = field.dataset;
      field.hidden = !!parent && !values[parent]?.includes(value);
      if (!field.hidden)
        values[key] = [...field.querySelectorAll("input,select")].map((el) =>
          el.value.trim(),
        );
    }
    return values;
  }
  function show() {
    const values = collect();
    steps.forEach((step, i) => (step.hidden = i !== index));
    all("li").forEach((li, i) =>
      li.setAttribute("aria-current", i === index ? "step" : "false"),
    );
    back.hidden = !index || done;
    status.textContent = "";
    submit.textContent = index === last ? "Validate details" : "Continue";
    if (index === last) {
      const list = $("dl");
      list.replaceChildren();
      function line(label, text) {
        const dt = document.createElement("dt"),
          dd = document.createElement("dd");
        dt.textContent = label;
        dd.textContent = text;
        list.append(dt, dd);
      }
      for (const f of fields)
        if (!f.hidden)
          line(
            f.querySelector("span").textContent,
            values[f.dataset.key].filter(Boolean).join(", ") || "—",
          );
      const files = $("[type=file]")?.files;
      if (files?.length)
        line("Local documents", Array.from(files, (f) => f.name).join(", "));
    }
  }
  function validate(f) {
    const invalid = [...f.querySelectorAll("input,select")].find(
      (el) =>
        !el.checkValidity() ||
        (el.required && !el.value.trim()) ||
        (el.type === "email" &&
          el.value &&
          !/^[^@\s]+@[^@\s.]+(?:\.[^@\s.]+)+$/.test(el.value)),
    );
    f.querySelector("small").textContent = invalid
      ? invalid.validationMessage ||
        (invalid.type === "email"
          ? "Enter a complete email address."
          : "Enter a value.")
      : "";
    invalid?.setAttribute("aria-invalid", "true");
    return invalid;
  }
  form.oninput = (e) => {
    const f = e.target.closest(".tfm-field");
    if (f) {
      f.querySelector("small").textContent = "";
      e.target.removeAttribute("aria-invalid");
      collect();
    }
  };
  back.onclick = () => {
    index--;
    show();
  };
  form.onclick = (e) => {
    const f = e.target.closest(".tfm-field");
    if (!f) return;
    const add = f.querySelector("[data-add]");
    if (e.target === add) {
      const row = f.querySelector(".tfm-row").cloneNode(true),
        input = row.querySelector("input,select");
      input.value = "";
      input.removeAttribute("aria-invalid");
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "Remove";
      remove.onclick = () => {
        row.remove();
        add.hidden = false;
        add.focus();
      };
      row.append(remove);
      add.before(row);
      input.focus();
      add.hidden =
        f.querySelectorAll(".tfm-row").length >= Number(f.dataset.limit);
    }
  };
  form.onsubmit = async (e) => {
    e.preventDefault();
    if (done) {
      form.reset();
      all(".tfm-row:not(:first-child)").forEach((row) => row.remove());
      all("[data-add]").forEach((b) => (b.hidden = false));
      done = false;
      index = 0;
      show();
      return;
    }
    if (index !== last) {
      const errors = fields
        .filter((f) => !f.hidden && steps[index].contains(f))
        .map(validate)
        .filter(Boolean);
      if (errors.length) {
        errors[0].focus();
        return;
      }
      index++;
      show();
      (steps[index].querySelector("input,select") || submit).focus();
      return;
    }
    submit.disabled = back.disabled = true;
    status.textContent = "Checking details…";
    const values = collect();
    try {
      const res = await fetch(form.action, {
        mode: "same-origin",
        redirect: "error",
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(values),
      });
      if (!res.ok) throw Error();
      const errors = await res.json();
      if (Object.keys(errors).length) {
        const f = fields.find((f) => Object.hasOwn(errors, f.dataset.key));
        if (!f) throw Error();
        index = steps.indexOf(f.closest("fieldset"));
        show();
        f.querySelector("small").textContent = errors[f.dataset.key];
        f.querySelector("input,select").focus();
        return;
      }
      done = true;
      back.hidden = true;
      status.textContent = "Validation passed.";
      submit.textContent = "Start over";
      form.dispatchEvent(
        new CustomEvent("formvalidated", { bubbles: true, detail: values }),
      );
    } catch {
      status.textContent = "Couldn’t validate these details. Please retry.";
    } finally {
      submit.disabled = back.disabled = false;
    }
  };
  show();
});
