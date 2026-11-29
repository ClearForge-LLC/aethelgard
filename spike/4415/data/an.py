import sys,re,math
def parse(txt):
    # tokenise with line numbers
    toks=re.finditer(r'\(|\)|"(?:[^"\\]|\\.)*"|[^\s()"]+|\n',txt)
    stack=[[]];line=1;lines=[[]]
    for m in toks:
        t=m.group()
        if t=='\n': line+=1;continue
        if t=='(':
            stack.append([]);lines.append(line)  # line of open
            stack[-1].append(('L',line))
        elif t==')':
            n=stack.pop();lines.pop();stack[-1].append(n)
        else:
            stack[-1].append(t.strip('"') if t[0]=='"' else t)
    return stack[0]
def ln(n): return n[0][1]
def items(n): return n[1:]
def head(n): return n[1] if len(n)>1 and isinstance(n[1],str) else None
def find(n,k): return [c for c in n[1:] if isinstance(c,list) and head(c)==k]
def f(n,k,i=0):
    r=find(n,k); return r[0][2+i] if r else None
def load(p):
    t=parse(open(p).read()); return t[0]
def run(p,tag):
    root=load(p)
    fps={};pads={};vias=[];segs=[];zones=[]
    netname={}
    for c in find(root,'net'): netname[c[2]]=c[3]
    for fp in find(root,'footprint'):
        ref=None
        for pr in find(fp,'property'):
            if pr[2]=='Reference': ref=pr[3]
        at=find(fp,'at')[0]; x,y=float(at[2]),float(at[3]); rot=float(at[4]) if len(at)>4 else 0
        lib=fp[2]; fps[ref]=(x,y,rot,lib,ln(fp))
        for pd in find(fp,'pad'):
            pa=find(pd,'at')[0]; px,py=float(pa[2]),float(pa[3])
            th=math.radians(rot); 
            # kicad rotation: y down, positive angle ccw visually -> x' = x cos + y sin
            X=x+px*math.cos(th)+py*math.sin(th); Y=y-px*math.sin(th)+py*math.cos(th)
            net=f(pd,'net',0); 
            nn=find(pd,'net'); net=nn[0][3] if nn and len(nn[0])>3 else (nn[0][2] if nn else None)
            sz=find(pd,'size')[0]; w,h=float(sz[2]),float(sz[3]); pr=float(pa[4]) if len(pa)>4 else rot
            if round(pr)%180==90: w,h=h,w
            pads[(ref,pd[2])]=(X,Y,net,ln(pd),find(pd,'layers')[0][2:] if find(pd,'layers') else [],w,h)
    for s in find(root,'segment'):
        a=find(s,'start')[0];b=find(s,'end')[0]
        segs.append(dict(a=(float(a[2]),float(a[3])),b=(float(b[2]),float(b[3])),w=float(find(s,'width')[0][2]),l=find(s,'layer')[0][2],net=find(s,'net')[0][2],ln=ln(s)))
    for v in find(root,'via'):
        a=find(v,'at')[0]
        vias.append(dict(p=(float(a[2]),float(a[3])),size=float(find(v,'size')[0][2]),drill=float(find(v,'drill')[0][2]),net=find(v,'net')[0][2],ln=ln(v),layers=find(v,'layers')[0][2:]))
    for z in find(root,'zone'):
        zones.append(z)
    return root,fps,pads,segs,vias,zones,netname
