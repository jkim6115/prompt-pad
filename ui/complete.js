// 커서 바로 앞의 @검색어. 공백이 있는 경로는 @"검색어 꼴이다. 없으면 null.
function mentionAt(text, caret) {
  const m = /(?:^|\s)(@(?:"([^"\n]*)|([^\s@"]*)))$/.exec(text.slice(0, caret));
  return m && { start: caret - m[1].length, end: caret, query: m[2] ?? m[3] };
}

// 파일 이름에 들어 있는 것 > 경로에 들어 있는 것 > 글자가 순서대로 있는 것.
function rank(files, query, limit = 50) {
  // macOS 파일 이름은 한글 자모가 풀려 있을 수 있어 합쳐서 비교한다.
  const q = query.normalize("NFC").toLowerCase();
  if (!q) return files.slice(0, limit);
  const scored = [];
  for (const file of files) {
    const path = file.normalize("NFC").toLowerCase();
    const name = path.slice(path.replace(/\/$/, "").lastIndexOf("/") + 1);
    let score;
    if (name.startsWith(q)) score = 0;
    else if (name.includes(q)) score = 1;
    else if (path.includes(q)) score = 2;
    else {
      let at = -1;
      for (const c of q) if ((at = path.indexOf(c, at + 1)) < 0) break;
      if (at < 0) continue;
      score = 3;
    }
    scored.push([score, path.length, file]);
  }
  return scored.sort((a, b) => a[0] - b[0] || a[1] - b[1]).slice(0, limit).map((s) => s[2]);
}

if (typeof module !== "undefined") module.exports = { mentionAt, rank };
