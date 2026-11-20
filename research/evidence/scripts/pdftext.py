import sys
from pypdf import PdfReader
r = PdfReader(sys.argv[1])
print("pages", len(r.pages), "meta", {k: str(v)[:80] for k, v in (r.metadata or {}).items()})
for i, p in enumerate(r.pages):
    print(f"\n===== page {i+1}")
    print(p.extract_text())
