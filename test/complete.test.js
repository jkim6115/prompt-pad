const test = require("node:test");
const assert = require("node:assert");
const { mentionAt, rank } = require("../ui/complete.js");

test("커서 앞의 @검색어를 찾는다", () => {
  assert.deepEqual(mentionAt("고쳐줘 @src/ma", 11), { start: 4, end: 11, query: "src/ma" });
  assert.deepEqual(mentionAt("@", 1), { start: 0, end: 1, query: "" });
  assert.deepEqual(mentionAt('@"my dir/"', 9), { start: 0, end: 9, query: "my dir/" });
  assert.equal(mentionAt('@"my dir/"', 10), null);
  assert.equal(mentionAt("a@b.com", 7), null);
  assert.equal(mentionAt("@file 뒤", 7), null);
});

test("이름이 맞는 파일을 먼저 보여준다", () => {
  const files = ["main/readme.md", "src/main.rs", "m/a/i/n.txt", "zzz"];
  assert.deepEqual(rank(files, "main"), ["src/main.rs", "main/readme.md", "m/a/i/n.txt"]);
});

test("자모가 풀린 한글 파일 이름도 찾는다", () => {
  const file = "문서/요구사항.md".normalize("NFD");
  assert.deepEqual(rank([file], "요구"), [file]);
});
