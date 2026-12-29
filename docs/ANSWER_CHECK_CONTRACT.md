# Markdown extraction and source mapping

The internal contract in `src/answer-check/contracts.ts` returns ordered
blocks with a one-based ordinal, opening line, and content start line. Use
`contentLine + localLine - 1` to map a one-based detector line back to the
document. LF, CRLF and CR use the same line numbering.

Each block carries its heading path, kind, and historical or negative-example
flag. A fence's first label identifies the language. A supported typed fence
can add one virtual repository-relative filename using `file=...` or
`path=...`. The extractor validates that name before returning it as metadata.
The answer check uses a scanner-owned staging name. Absolute, traversing, device, and Git-internal paths
are refused. The supplied name has no meaning in the scanned repository.

Use `answerSourceLine(block, localLine)` to map detector evidence. The second
line of a Dockerfile block opening on line 4 maps to line 6. An unclosed fence retains its opening and content start lines and
carries an explicit reason. Unknown or invalid blocks never reach the scan
engine. The extractor caps input at 1 MB and 100 blocks. Content is kept only
for evaluation. Shareable reports use mapped evidence.
