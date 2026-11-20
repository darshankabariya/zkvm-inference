import sys,re,html
t=open(sys.argv[1],encoding="utf-8",errors="replace").read()
t=re.sub(r"(?is)<(script|style)[^>]*>.*?</\1>"," ",t); t=re.sub(r"(?s)<[^>]+>"," ",t); t=html.unescape(t); t=re.sub(r"\s+"," ",t)
open(sys.argv[2],"w").write(t); print(sys.argv[2],len(t))
