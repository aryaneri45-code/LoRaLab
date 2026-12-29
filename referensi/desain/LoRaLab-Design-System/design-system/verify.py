"""Pemeriksaan statis LoRaLab UI. Hanya --sync yang menulis tokens.json."""
import argparse
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent


def text(file):
    return (HERE / file).read_text(encoding="utf8")


def check(ok, desc):
    if not ok:
        raise ValueError(desc)


def luminance(value):
    check(re.fullmatch(r"#[0-9a-fA-F]{6}", value), "Warna perlu HEX 6 digit " + value)
    rgb = [int(value[i:i+2], 16) / 255 for i in (1, 3, 5)]
    linear = [n/12.92 if n <= .04045 else ((n+.055)/1.055)**2.4 for n in rgb]
    return sum(c*x for c,x in zip((.2126, .7152, .0722), linear))


def contrast(t, pairs, threshold):
    values=[]
    for a,b in pairs:
        low,high=sorted(luminance(t["--ll-"+k]) for k in (a,b))
        ratio=(high+.05)/(low+.05)
        check(ratio>=threshold, f"Kontras {a} dan {b} hanya {ratio:.2f}")
        values.append(ratio)
    return min(values)


def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--sync",action="store_true",help="Perbarui tokens.json dari tokens.css")
    args=ap.parse_args()
    css=text("tokens.css")
    blocks=re.findall(r':root(?:\[data-theme="dark"\])?\s*\{([^}]+)\}',css)
    check(len(blocks)==4,"Periksa empat blok token dan urutannya")
    spec={"source":"tokens.css"}
    for name, block in zip(("light","darkOverrides","mobileOverrides","reducedMotion"),blocks):
        values=re.findall(r'(--ll-[\w-]+):\s*([^;]+);',block)
        spec[name]=dict(values)
        check(len(spec[name])==len(values), "Token didefinisikan dua kali di "+name)
    refs=set(re.findall(r'var\((--ll-[\w-]+)',text("components.css")+text("showcase.css")))
    missing=refs-set(spec['light'])
    check(not missing,"Token belum ada "+str(missing))
    for file in ('manrope','jetbrains-mono'):
        check((HERE/'fonts'/(file+'.woff2')).read_bytes().startswith(b'wOF2'),file)
        check("SIL OPEN FONT LICENSE" in text("fonts/LICENSE-"+file+".txt").upper(),file)
    fg=[("ink","bg"),("ink","surface"),("muted","soft"),("muted","surface"),("muted","bg"),
        ("accent","surface"),("on-accent","accent"),("on-accent","hover"),("nav-text","nav"),("mint","nav-active")]
    fg.extend((k,k+"-bg")for k in ("info","good","warn","bad","violet"))
    ui=[("control-line","surface"),("focus","surface")]+[("sf"+str(k),"surface") for k in range(7,13)]
    for mode in ("light","dark"):
        t=spec["light"].copy()
        if mode=="dark":
            t.update(spec["darkOverrides"])
        print(f"{mode} • kontras terendah  {contrast(t,fg,4.5):.2f} teks  {contrast(t,ui,3):.2f} kontrol dan grafik")
    check(not re.search(r'(?:src|href)="https?://',text("preview.html")), "Ada aset eksternal")
    check(len(re.findall(r'^\| v\d\.\d',text("PETA.md"),re.M))==10,"Peta versi tidak lengkap")
    progress=HERE.parent/"docs/PROGRESS.md"
    if progress.exists():
        linked=set(re.findall(r'V\d\d-\d\d',text("PETA.md")))
        check(linked.issubset(set(re.findall(r'V\d\d-\d\d',progress.read_text(encoding="utf8")))), "ID tidak cocok dengan progres")
    if args.sync:
        (HERE/"tokens.json").write_text(json.dumps(spec,indent=2)+"\n",encoding="utf8")
    check(spec==json.loads(text("tokens.json")),"tokens.json tertinggal. Jalankan dengan --sync")
    print("Token, kontras terpilih, font dan peta rilis sesuai. Uji UI tetap diperlukan.")


if __name__=="__main__":
    try:
        main()
    except (OSError,ValueError,KeyError) as error:
        print(error,file=sys.stderr)
        sys.exit(1)
