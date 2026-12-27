#!/usr/bin/env python3
"""Browser tests for the web typer (docs/index.html), run in a real Chromium with phone, tablet
and desktop emulation: layout at many sizes, touch targets, hover, theme, switches, landscape with the
keyboard open, typing through real key events (including a fuzz test against whole-word rendering),
phone-keyboard composition, clipboard fallback, contrast, accessible names.

    pip install playwright && playwright install chromium     (once)
    python tests/web/test_web.py                              (after: python tools/build_web.py)

Environment: WEB_URL (default: file://<repo>/docs/index.html), CHROME_PATH (a Chromium binary to use
instead of Playwright's own). Exit code 1 if any check fails.
"""
import os, pathlib, random, sys
from playwright.sync_api import sync_playwright
CHROME=os.environ.get("CHROME_PATH") or None
ROOT=pathlib.Path(__file__).resolve().parents[2]
URL=os.environ.get("WEB_URL") or (ROOT/"docs"/"index.html").as_uri()
UA_M="Mozilla/5.0 (Linux; Android 14; SM-S931B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0 Mobile Safari/537.36"
results=[];fails=0
def check(name,ok,detail=""):
    global fails
    results.append((name,ok,detail))
    if not ok: fails+=1
    print(("PASS " if ok else "FAIL ")+name+(("  -> "+str(detail)) if detail!="" else ""))
def ctx(b,w,h,touch=True,scheme="light",dpr=2):
    return b.new_context(viewport={"width":w,"height":h},device_scale_factor=dpr,is_mobile=touch,has_touch=touch,color_scheme=scheme,
                         user_agent=UA_M if touch else None)
def page(c,errs):
    pg=c.new_page()
    pg.on("console",lambda m: errs.append(m.type+": "+m.text) if m.type in("error","warning") else None)
    pg.on("pageerror",lambda e: errs.append("PAGEERROR: "+str(e)))
    pg.goto(URL); pg.wait_for_timeout(300); return pg
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=CHROME,args=["--no-sandbox"])
    errs=[]
    # ---- T1: no sideways scrolling at many sizes (touch phones and a desktop window)
    sizes=[(280,600),(320,568),(360,780),(375,667),(390,844),(412,915),(480,800),(600,900),(601,900),(768,1024),(820,1180),(1024,768),(1280,800),(1920,1080),
           (667,375),(740,360),(784,361),(844,390),(932,430),(1024,600),(320,240),(440,300),(480,320),(568,320)]
    bad=[]
    for (w,h) in sizes:
        for touch in (True,False):
            c=ctx(b,w,h,touch);pg=page(c,errs)
            for st in ("closed","open"):
                if st=="open": pg.evaluate("document.querySelectorAll('details').forEach(d=>d.open=true)")
                sw=pg.evaluate("document.documentElement.scrollWidth");
                wide=pg.evaluate("""()=>{const W=innerWidth;const out=[];document.querySelectorAll('body *').forEach(e=>{const cs=getComputedStyle(e);if(cs.display==='none'||cs.position==='fixed')return;const r=e.getBoundingClientRect();if(r.width&&r.right>W+1)out.push(e.tagName+'#'+e.id+'.'+e.className+' '+Math.round(r.right))});return out.slice(0,3)}""")
                if sw>w or wide: bad.append((w,h,touch,st,sw,wide))
            c.close()
    check("T1 no horizontal overflow, 24 sizes x touch/mouse x sections closed/open",not bad,bad[:4])
    # ---- T2: phone portrait layout
    c=ctx(b,360,780);pg=page(c,errs)
    m=pg.evaluate("""()=>{const q=s=>document.querySelector(s).getBoundingClientRect();return {introBottom:q('.intro').bottom,sw:q('.switch'),ta:q('#ta'),bar:q('.bar'),theme:q('#theme')}}""")
    check("T2a empty gap above the switches is gone (<= 24px)",m["sw"]["top"]-m["introBottom"]<=24,round(m["sw"]["top"]-m["introBottom"]))
    check("T2b typing box starts in the top third of the screen",m["ta"]["top"]<260,round(m["ta"]["top"]))
    check("T2c typing box height >= 150",m["ta"]["height"]>=150,round(m["ta"]["height"]))
    lab=pg.evaluate("()=>['#clear','#copy','#save'].map(s=>document.querySelector(s).textContent)")
    check("T2d bar labels are Clear/Copy/Save",lab==["Clear","Copy","Save"],lab)
    trunc=pg.evaluate("""()=>[...document.querySelectorAll('button')].filter(b=>b.offsetParent&&b.scrollWidth>b.clientWidth+1).map(b=>b.id||b.textContent)""")
    check("T2e no button text is cut off",not trunc,trunc)
    check("T2f live inspector hidden, key chart closed on phones",pg.evaluate("()=>[getComputedStyle(document.querySelector('#insp')).display,document.querySelector('#keys').open]")==["none",False])
    check("T2g resize handle removed on touch",pg.evaluate("getComputedStyle(document.querySelector('#ta')).resize")=="none")
    # ---- T3: tap targets >= 44 px on touch
    small=pg.evaluate("""()=>{const out=[];const sel='button,select,summary,a.btn,label.ck,input[type=checkbox]';
      document.querySelectorAll(sel).forEach(e=>{if(!e.offsetParent)return;const r=e.getBoundingClientRect();
        let w=r.width,h=r.height; if(e.tagName==='INPUT'){const l=e.closest('label');if(l){const lr=l.getBoundingClientRect();h=lr.height;w=lr.width}}
        if(e.tagName==='SUMMARY'){h=r.height+20}   /* padding area counts: padding 10 + margin -10 */
        if(h<43.5||w<43.5)out.push((e.id||e.className||e.tagName)+' '+Math.round(w)+'x'+Math.round(h))});return out}""")
    check("T3 every visible control is at least 44x44 px on a phone",not small,small[:6])
    # ---- T4: no sticky hover after a tap
    pg.tap("#theme");pg.wait_for_timeout(100)
    bc=pg.evaluate("()=>[getComputedStyle(document.querySelector('#theme')).borderTopColor,getComputedStyle(document.documentElement).getPropertyValue('--accent').trim()]")
    check("T4a theme button keeps no orange border after a tap",bc[0]!="rgb(184, 80, 10)",bc)
    pg.evaluate("document.querySelector('#keys').open=true")
    pg.tap(".kc >> nth=0");pg.wait_for_timeout(100)
    bc=pg.evaluate("()=>getComputedStyle(document.querySelector('.kc')).borderTopColor")
    check("T4b key tile keeps no orange border after a tap",bc!="rgb(184, 80, 10)" and bc!="rgb(240, 147, 63)",bc)
    c.close()
    # mouse devices still get hover
    c=ctx(b,1280,800,touch=False);pg=page(c,errs)
    pg.hover("#theme");pg.wait_for_timeout(100)
    bc=pg.evaluate("()=>getComputedStyle(document.querySelector('#theme')).borderTopColor")
    check("T4c mouse hover still highlights the theme button",bc=="rgb(184, 80, 10)",bc)
    check("T4d desktop shows the Ctrl+Shift+K hint",pg.evaluate("getComputedStyle(document.querySelector('.kbd-hint')).display")!="none")
    check("T4e desktop: textarea can still be resized",pg.evaluate("getComputedStyle(document.querySelector('#ta')).resize")=="vertical")
    d=pg.evaluate("()=>({lg:getComputedStyle(document.querySelector('#vedic .lg')).display,sm:getComputedStyle(document.querySelector('#vedic .sm')).display,ins:getComputedStyle(document.querySelector('#insp')).display})")
    check("T4f desktop shows full switch labels and the inspector",d["lg"]!="none" and d["sm"]=="none" and d["ins"]!="none",d)
    c.close()
    # ---- T5: footer buttons level, About stacked on phone
    c=ctx(b,360,780);pg=page(c,errs);pg.evaluate("document.querySelector('#about').open=true")
    f=pg.evaluate("""()=>{const a=document.querySelector('#bug').getBoundingClientRect(),b=document.querySelector('footer a.btn').getBoundingClientRect();
        return {dTop:Math.abs(a.top-b.top),dH:Math.abs(a.height-b.height)}}""")
    check("T5a footer buttons are level and equally tall",f["dTop"]<1 and f["dH"]<1,f)
    cr=pg.evaluate("""()=>{const dt=document.querySelector('dl.credits dt').getBoundingClientRect(),dd=document.querySelector('dl.credits dd').getBoundingClientRect();return {stacked:dd.top>=dt.bottom-1,ddW:dd.width}}""")
    check("T5b About & credits stacks label over text on a phone",cr["stacked"] and cr["ddW"]>250,cr)
    link=pg.evaluate("""()=>{const a=[...document.querySelectorAll('dl.credits a')].find(a=>a.textContent.startsWith('github.com'));return a.getClientRects().length}""")
    check("T5c the github.com link is not broken across lines",link==1,link)
    c.close()
    # ---- T6: theme cycle, three drawn icons
    c=ctx(b,360,780);pg=page(c,errs)
    seq=[]
    for i in range(4):
        seq.append(pg.evaluate("()=>{const b=document.querySelector('#theme');const vis=[...b.querySelectorAll('svg')].filter(s=>getComputedStyle(s).display!=='none').map(s=>s.getAttribute('class'));return [b.dataset.state,b.getAttribute('aria-label'),vis.join(),document.documentElement.getAttribute('data-theme')]}"))
        pg.tap("#theme")
    ok=seq[0][:3]==["auto","Theme: automatic","i-auto"] and seq[1][:3]==["light","Theme: light","i-light"] and seq[2][:3]==["dark","Theme: dark","i-dark"] and seq[3][0]=="auto"
    check("T6 theme button cycles auto, light, dark, auto with one drawn icon each",ok,seq)
    c.close()
    # ---- T7: OFF state of the switches
    c=ctx(b,360,780);pg=page(c,errs)
    on=pg.evaluate("()=>{const d=document.querySelector('#vedic .dot'),t=document.querySelector('#vedic');return [getComputedStyle(d).backgroundColor,getComputedStyle(t).borderTopStyle]}")
    pg.tap("#vedic");pg.wait_for_timeout(100)
    off=pg.evaluate("()=>{const d=document.querySelector('#vedic .dot'),t=document.querySelector('#vedic');return [getComputedStyle(d).backgroundColor,getComputedStyle(t).borderTopStyle,t.getAttribute('aria-pressed')]}")
    check("T7 OFF switch: hollow dot, dashed border, aria-pressed=false",on[1]=="solid" and off[0]=="rgba(0, 0, 0, 0)" and off[1]=="dashed" and off[2]=="false",(on,off))
    c.close()
    # ---- T8: typing in the real browser
    c=ctx(b,1280,800,touch=False);pg=page(c,errs)
    def typed(keys,reset=True):
        if reset: pg.fill("#ta","");pg.evaluate("document.querySelector('#clear').click()")
        pg.focus("#ta"); pg.keyboard.type(keys); return pg.input_value("#ta")
    cases=[("namaste","ನಮಸ್ತೆ"),("kannaDa","ಕನ್ನಡ"),("saMskRRita","ಸಂಸ್ಕೃತ"),("kShetra","ಕ್ಷೆತ್ರ"),("agni'mILE'","ಅಗ್ನಿ\u0951ಮೀಳೇ\u0951"),
           ("ka_","ಕ\u0952"),("g`M","\uA8F3"),("2026","೨೦೨೬"),("jQa","ಜ಼"),("M","M"),("`","`"),("ka M","ಕ M"),("c`H","ಚ್ಃ"),("Siva","ಶಿವ")]
    bad=[(k,typed(k),w) for k,w in cases if typed(k)!=w]
    check("T8a typing: 14 words and signs come out right",not bad,bad)
    long="ka"*40+"a"; got=typed(long)
    check("T8b a word of 81 keys continues (…ಕಾ)",got=="ಕ"*39+"ಕಾ",len(got))
    pg.fill("#ta","");pg.evaluate("document.querySelector('#clear').click()");pg.focus("#ta");pg.keyboard.type("kaM'");
    pg.keyboard.press("Backspace");a=pg.input_value("#ta");pg.keyboard.press("Backspace");b2=pg.input_value("#ta");pg.keyboard.press("Backspace");c3=pg.input_value("#ta")
    check("T8c Backspace undoes one key at a time",(a,b2,c3)==("ಕಂ","ಕ","ಕ್"),(a,b2,c3))
    pg.fill("#ta","");pg.evaluate("document.querySelector('#clear').click()");pg.focus("#ta");pg.keyboard.type("namaste");pg.keyboard.press("Control+z");z=pg.input_value("#ta")
    check("T8d Ctrl+Z (browser undo) still works after typing",z!="ನಮಸ್ತೆ",repr(z))
    pg.keyboard.press("Control+Shift+K");pg.keyboard.type("ka");off=pg.input_value("#ta")
    check("T8e Ctrl+Shift+K switches Kannada typing off (English letters)",off.endswith("ka") and "ಕ" not in off.replace(z,"",1),repr(off))
    pg.keyboard.press("Control+Shift+K")
    # copy / clipboard fallback: file:// is not a secure context
    c.grant_permissions(["clipboard-read","clipboard-write"]) if False else None
    pg.fill("#ta","");pg.evaluate("document.querySelector('#clear').click()");pg.focus("#ta");pg.keyboard.type("namaste")
    pg.evaluate("Object.defineProperty(navigator,'clipboard',{value:{writeText:()=>Promise.reject(new Error('blocked'))},configurable:true})")
    pg.click("#copy");pg.wait_for_timeout(200)
    t=pg.evaluate("()=>[document.querySelector('#toast').textContent,document.querySelector('#toast').classList.contains('show'),document.querySelector('#copy').textContent,getSelection().toString()]")
    check("T8f blocked clipboard: toast explains, text is selected, button label unchanged",t[1] and "Ctrl+C" in t[0] and t[2]=="Copy" and t[3]=="ನಮಸ್ತೆ",t)
    pg.evaluate("Object.defineProperty(navigator,'clipboard',{value:{writeText:()=>Promise.resolve()},configurable:true})")
    pg.click("#copy");pg.wait_for_timeout(100)
    check("T8g working clipboard: button says Copied, then Copy again",pg.text_content("#copy")=="Copied")
    pg.wait_for_timeout(1900)
    check("T8h button label returns to Copy",pg.text_content("#copy")=="Copy",pg.text_content("#copy"))
    # translit + convert
    pg.select_option("#trMode","iast");tr=pg.text_content("#trOut")
    check("T8i transliteration panel updates (IAST of ನಮಸ್ತೆ)",tr.strip()=="namaste",repr(tr))
    pg.evaluate("document.querySelector('#cv').open=true");pg.fill("#cvIn","नमस्ते");pg.select_option("#cvMode","deva");cv=pg.text_content("#cvOut")
    check("T8j Convert text: Devanagari to Kannada",cv=="ನಮಸ್ತೇ" or cv.startswith("ನಮಸ್ತ"),cv)
    c.close()
    # ---- T9: landscape phone
    for (w,h) in [(784,361),(740,360),(932,430),(667,375)]:
        c=ctx(b,w,h);pg=page(c,errs)
        m=pg.evaluate("""()=>{const q=s=>document.querySelector(s).getBoundingClientRect();return {ta:q('#ta'),sw:q('.switch'),h1:q('h1'),pvis:getComputedStyle(document.querySelector('.intro p')).display,ins:getComputedStyle(document.querySelector('#insp')).display}}""")
        check(f"T9a landscape {w}x{h}: compact header, no intro text, no inspector, typing box visible without scrolling",
              m["pvis"]=="none" and m["ins"]=="none" and m["ta"]["top"]<110 and m["ta"]["bottom"]<=h and m["ta"]["height"]>=90,
              {"ta_top":round(m["ta"]["top"]),"ta_h":round(m["ta"]["height"]),"intro":m["pvis"]})
        sw_ok=pg.evaluate("()=>{const s=document.querySelector('.switch').getBoundingClientRect();return s.right<=innerWidth&&s.height<60}")
        check(f"T9b landscape {w}x{h}: switches share the title row",sw_ok)
        c.close()
    # keyboard open in landscape: the page area above the keyboard is about 74-160 css px high
    for h in (74,120,160):
        c=ctx(b,784,h);pg=page(c,errs);pg.focus("#ta");pg.wait_for_timeout(150)
        m=pg.evaluate("""()=>{const q=s=>document.querySelector(s).getBoundingClientRect();return {hdr:getComputedStyle(document.querySelector('header')).display,bar:getComputedStyle(document.querySelector('.bar')).display,ta:q('#ta')}}""")
        check(f"T9c landscape, keyboard open (page area {h}px): typing box fills the area, header hidden",m["hdr"]=="none" and m["ta"]["height"]>=min(56,h-16) and m["ta"]["bottom"]<=h+1,{k:(round(v) if isinstance(v,float) else v) for k,v in {"top":m['ta']['top'],"h":m['ta']['height'],"hdr":m['hdr']}.items()})
        pg.keyboard.type("namaste");v=pg.input_value("#ta")
        check(f"T9d landscape, keyboard open ({h}px): typing still works",v=="ನಮಸ್ತೆ",v)
        c.close()
    # ---- T10: tablets
    for (w,h) in [(768,1024),(820,1180),(1024,768)]:
        c=ctx(b,w,h);pg=page(c,errs)
        m=pg.evaluate("""()=>{const q=s=>document.querySelector(s).getBoundingClientRect();return {ta:q('#ta'),ins:getComputedStyle(document.querySelector('#insp')).display,lg:getComputedStyle(document.querySelector('#power .lg')).display,tgt:Math.min(...[...document.querySelectorAll('button')].filter(b=>b.offsetParent).map(b=>b.getBoundingClientRect().height))}}""")
        check(f"T10 tablet {w}x{h}: full labels, inspector shown, all buttons >= 44px high",m["lg"]!="none" and m["ins"]!="none" and m["tgt"]>=43.5,{"minBtnH":round(m["tgt"])})
        c.close()
    # ---- T11: JS errors / warnings
    check("T11 no console errors or page errors anywhere",not errs,errs[:5])
    # ---- T12: contrast (WCAG AA) in light and dark, phone
    for scheme in ("light","dark"):
        c=ctx(b,360,780,scheme=scheme);pg=page(c,errs)
        pg.evaluate("document.querySelectorAll('details').forEach(d=>d.open=true)")
        low=pg.evaluate("""()=>{
          function parse(c){const m=c.match(/rgba?\\(([^)]+)\\)/);if(!m)return null;const p=m[1].split(',').map(Number);return {r:p[0],g:p[1],b:p[2],a:p.length>3?p[3]:1}}
          function lum(c){const f=v=>{v/=255;return v<=0.03928?v/12.92:Math.pow((v+0.055)/1.055,2.4)};return 0.2126*f(c.r)+0.7152*f(c.g)+0.0722*f(c.b)}
          function bg(e){while(e){const c=parse(getComputedStyle(e).backgroundColor);if(c&&c.a>0.99)return c;e=e.parentElement}return {r:255,g:255,b:255,a:1}}
          const out=[];const seen=new Set();
          document.querySelectorAll('body *').forEach(e=>{
            if(!e.offsetParent&&getComputedStyle(e).position!=='fixed')return;
            const own=[...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim());if(!own)return;
            const cs=getComputedStyle(e);if(cs.visibility==='hidden'||+cs.opacity===0)return;
            const fg=parse(cs.color),b=bg(e);const L1=lum(fg),L2=lum(b);const ratio=(Math.max(L1,L2)+0.05)/(Math.min(L1,L2)+0.05);
            const size=parseFloat(cs.fontSize),bold=+cs.fontWeight>=700;const large=size>=24||(size>=18.66&&bold);
            const need=large?3:4.5;const key=e.tagName+e.className+Math.round(ratio*10);
            if(ratio<need&&!seen.has(key)){seen.add(key);out.push(e.tagName+'.'+e.className+'#'+e.id+' "'+e.textContent.trim().slice(0,20)+'" '+ratio.toFixed(2)+' need '+need)}});
          return out}""")
        check(f"T12 text contrast meets WCAG AA ({scheme} theme)",not low,low[:6])
        c.close()
    # ---- T13: accessible names
    c=ctx(b,360,780);pg=page(c,errs)
    nm=pg.evaluate("""()=>[...document.querySelectorAll('button,select,textarea,input,summary,a')].filter(e=>e.offsetParent||e.tagName==='SUMMARY').map(e=>{
        const l=e.labels&&e.labels[0]?e.labels[0].textContent:'';const n=(e.getAttribute('aria-label')||l||e.textContent||e.title||e.placeholder||'').trim();return [e.tagName+'#'+e.id,n]}).filter(x=>!x[1])""")
    check("T13 every control has an accessible name",not nm,nm[:5])
    ids=pg.evaluate("()=>{const a=[...document.querySelectorAll('[id]')].map(e=>e.id);return a.filter((x,i)=>a.indexOf(x)!==i)}")
    check("T14 no duplicate ids",not ids,ids)
    c.close()
    # ---- T15: fuzz: 400 random key strings through real key events == whole-word rendering
    random.seed(20261227)
    alpha=list("kgcjTDNtdnpbmyrlvwshLxSfaAiIuUeEoO~MHQZ:KGJPB`'_^\"\\q ")
    c=ctx(b,1280,800,touch=False);pg=page(c,errs)
    pg.evaluate("""()=>{window.__exp=(s)=>{let out='',run='';for(const ch of s){
        const consumed=isFirst(ch)&&!(ch==='`'&&run==='');
        if(consumed){run+=ch}else{out+=render(run)+ch;run=''}}
        return out+render(run)}}""")
    bad=[]
    for it in range(400):
        s="".join(random.choice(alpha) for _ in range(random.randint(1,40)))
        pg.evaluate("()=>{document.querySelector('#ta').value='';reset()}")
        pg.focus("#ta");pg.keyboard.type(s)
        got=pg.input_value("#ta");exp=pg.evaluate("s=>window.__exp(s)",s)
        if got!=exp: bad.append((s,got,exp))
    check("T15 fuzz: 400 random key strings typed one key at a time equal rendering the whole word at once",not bad,bad[:2])
    c.close()
    # ---- T16: phone keyboards: single-character commits, composition (word suggestions), multi-character insert
    c=ctx(b,360,780);pg=page(c,errs);cdp=c.new_cdp_session(pg);pg.tap("#ta")
    for ch in "namaste": cdp.send("Input.insertText",{"text":ch})
    v1=pg.input_value("#ta")
    pg.evaluate("()=>{document.querySelector('#ta').value='';reset()}")
    cdp.send("Input.imeSetComposition",{"text":"nam","selectionStart":3,"selectionEnd":3})
    cdp.send("Input.imeSetComposition",{"text":"namaste","selectionStart":7,"selectionEnd":7})
    cdp.send("Input.insertText",{"text":"namaste"})
    v2=pg.input_value("#ta");hint=pg.evaluate("()=>!document.querySelector('#mob').hidden")
    pg.evaluate("()=>{document.querySelector('#ta').value='';reset()}")
    cdp.send("Input.insertText",{"text":"hello world"});v3=pg.input_value("#ta")
    check("T16a phone keyboard sending one character at a time converts",v1=="ನಮಸ್ತೆ",v1)
    check("T16b composition (word suggestions): text kept, hint shown",v2.strip()!="" and hint,(v2,hint))
    check("T16c multi-character insert is left alone",v3=="hello world",v3)
    c.close()
    check("T17 no console errors or page errors in the fuzz and phone-keyboard runs",not errs,errs[:5])
    b.close()
print("\n%d checks, %d failed"%(len(results),fails))
sys.exit(1 if fails else 0)
