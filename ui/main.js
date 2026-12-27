const { invoke } = window.__TAURI__.core;
const box = document.getElementById("text");
const list = document.getElementById("files");
const error = document.getElementById("error");

let indexed = false;
let projectFiles = null; // Promise. 처음 @를 칠 때 한 번만 읽는다.
let mention = null;
let picked = 0;
let finishing = false;
let ready = false;
let failed = false; // 마지막 저장이 실패했는지

invoke("load").then((loaded) => {
  box.value = loaded.text;
  indexed = loaded.indexed;
  box.setSelectionRange(box.value.length, box.value.length);
  box.scrollTop = box.scrollHeight;
  box.focus();
  ready = true;
  invoke("ready");
}, showError);

function showError(e) {
  error.textContent = String(e);
  error.hidden = false;
}

async function finish(closing) {
  if (finishing || !ready) return;
  finishing = true;
  error.hidden = true;
  // 초점을 빼서 조합 중인 한글을 확정한 뒤 읽는다.
  box.blur();
  await new Promise((r) => setTimeout(r, 0));
  try {
    await invoke("finish", { text: box.value }).catch((e) => {
      // 저장에 실패한 창을 또 닫으면 글을 클립보드에 남기고 닫는다.
      if (closing && failed) return invoke("abandon", { text: box.value });
      failed = true;
      throw `${e} 창을 닫으면 글을 클립보드에 복사합니다.`;
    });
  } catch (e) {
    showError(e);
    finishing = false;
    box.focus();
  }
}

function closeList() {
  mention = null;
  list.hidden = true;
}

async function updateList() {
  const found = box.selectionStart === box.selectionEnd && mentionAt(box.value, box.selectionStart);
  if (!found) return closeList();
  mention = found;
  let files, query = found.query;
  if (indexed) {
    files = await (projectFiles ??= invoke("project_files"));
  } else {
    const cut = query.lastIndexOf("/") + 1;
    files = await invoke("list_dir", { dir: query.slice(0, cut) });
    query = query.slice(cut);
    if (!query.startsWith(".")) files = files.filter((f) => !f.slice(cut).startsWith("."));
  }
  if (mention !== found) return; // 기다리는 동안 더 입력했다.
  const matches = rank(files, query);
  if (!matches.length) return closeList();
  list.replaceChildren(...matches.map((file) => {
    const li = document.createElement("li");
    li.textContent = file;
    return li;
  }));
  list.hidden = false;
  pick(0);
}

// 커서가 검색어 끝을 떠났으면 목록은 더 이상 맞지 않는다.
function closeIfMoved() {
  if (mention && (box.selectionStart !== mention.end || box.selectionEnd !== mention.end)) closeList();
}

function pick(i) {
  const n = list.children.length;
  picked = (i + n) % n;
  [...list.children].forEach((li, j) => li.setAttribute("aria-selected", j === picked));
  list.children[picked].scrollIntoView({ block: "nearest" });
}

function accept() {
  const file = list.children[picked].textContent;
  const isDir = file.endsWith("/");
  const quote = /\s/.test(file);
  // @"폴더/|" 처럼 닫는 따옴표 앞에서 찾는 중이면 그 따옴표까지 바꾼다.
  const open = box.value[mention.start + 1] === '"' && box.value[mention.end] === '"';
  box.setSelectionRange(mention.start, mention.end + (open ? 1 : 0));
  closeList();
  // execCommand라야 실행 취소가 된다. 폴더면 이어서 그 안을 찾는다.
  document.execCommand("insertText", false, (quote ? `@"${file}"` : `@${file}`) + (isDir ? "" : " "));
  if (isDir && quote) {
    box.setSelectionRange(box.selectionStart - 1, box.selectionStart - 1);
    updateList();
  }
}

document.addEventListener("keydown", (e) => {
  const mod = e.metaKey || e.ctrlKey;
  // 한글 조합 중에는 key가 달라질 수 있어 code로 본다.
  if (mod && !e.altKey && ["Enter", "NumpadEnter", "KeyS"].includes(e.code)) {
    e.preventDefault();
    return finish();
  }
  closeIfMoved();
  if (list.hidden || !mention || e.isComposing || mod) return;
  const action = {
    ArrowDown: () => pick(picked + 1),
    ArrowUp: () => pick(picked - 1),
    Enter: accept,
    Tab: accept,
    Escape: closeList,
  }[e.key];
  if (action && !e.shiftKey) {
    e.preventDefault();
    action();
  }
});
box.addEventListener("input", updateList);
box.addEventListener("click", closeList);
document.addEventListener("selectionchange", closeIfMoved);
list.addEventListener("mousedown", (e) => {
  e.preventDefault();
  const i = [...list.children].indexOf(e.target);
  if (i >= 0) { picked = i; accept(); }
});
window.__TAURI__.event.listen("finish", () => finish(true));
