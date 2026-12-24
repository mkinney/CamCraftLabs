# The cast iron pipe spool of CamCraftLabs#970: writes the SolidCraft command scripts
# casting.json, mold.json and corebox.json (the split pattern with core prints, the core, the core
# box, the sand halves and a drag and cope flask with three pins). Our own script.
# Dimensions: US Navy Patternmaker 3 & 2, NAVTRA 10578-C (1973), figure 14-2, printed pp. 368-369
# (flanges 6 1/2 dia and 13/16 thick, bore 2 1/2, pipe wall 5/16, 5 between the flanges, fillets
# 1/4). Pattern shrinkage and core-print lengths: Foundry Manual, US Navy NAVSHIPS 250-0334 (1958),
# tables 3 and 4 (gray iron 1/8 in per ft; core print 2 in for a core up to 1 1/2 dia). Both are US
# Navy works; the dimensions are used with the citation. The 2 in of sand round the pattern and the
# flask wall and pins are our own choices, not from the course. Run: python3 make_pipe_spool.py.
import json
I=25.4; k=1+0.125/12            # gray iron, 1/8 in per ft, NAVSHIPS 250-0334 table 4
C=lambda c,**p: dict(command=c,params=p)
def rev(name,pts,s=1): # half profile (x, r) in inches, turned about X
    P=[[round(x*I*s,4),round(r*I*s,4)] for x,r in pts]
    return [C("sketch.create",plane="XY",name=name+" profile"),C("sketch.line",points=P,closed=True),C("sketch.finish"),C("solid.revolve",axis="x",angle=360,name=name,body_name=name,operation="new")]
def cyl(body,r,L,x,op="new",name=None,s=1):
    p=dict(radius=round(r*I*s,4),height=round(L*I*s,4),base=[round(x*I*s,4),0,0],axis="X",operation=op,name=name or body)
    if op=="new": p["body_name"]=body
    else: p["targets"]=[body]
    return C("solid.cylinder",**p)
def box(body,a,b,op="new",name=None):
    p=dict(length=round((b[0]-a[0])*I,4),width=round((b[1]-a[1])*I,4),height=round((b[2]-a[2])*I,4),corner=[round(v*I,4) for v in a],operation=op,name=name or body)
    if op=="new": p["body_name"]=body
    else: p["targets"]=[body]
    return C("solid.box",**p)
body,fl,R,rb,ro=2.5,13/16,3.25,1.25,1.25+5/16
half=[(0,0),(0,ro),(body,ro),(body,R),(body+fl,R),(body+fl,0)]
sym=lambda h:[(-x,r) for x,r in reversed(h[1:])]+h[2:]
casting=rev("Casting",[( -body-fl,0),(-body-fl,R),(-body,R),(-body,ro),(body,ro),(body,R),(body+fl,R),(body+fl,0)])
f=lambda x,r,s=1:[round(x*I*s,4),round(r*I*s,4),0]
casting+=[C("solid.fillet",edges=[f(body,ro),f(-body,ro)],radius=.25*I,name="Fillets"),cyl("Casting",rb,2*(body+fl)+1,-(body+fl)-.5,"cut","Bore")]
F,d=1/8,1/16; o=body+fl+F; pr=2.5; e=o+d+pr   # finish, draft, core print length = core diameter (table 3)
pat=[(-e,0),(-e,rb),(-o-d,rb),(-o,R+F),(-body,R+F),(-body+d,ro),(body-d,ro),(body,R+F),(o,R+F),(o+d,rb),(e,rb),(e,0)]
pattern=rev("Pattern",pat,k)+[C("solid.fillet",edges=[f(body-d,ro,k),f(-body+d,ro,k)],radius=.25*I*k,name="Pattern fillets")]
cr,cl=rb-.004,2*e-.02   # the core: 0.004 in smaller in radius and 0.01 in shorter at each end than its prints, so it goes in; the core box makes this size
E=e*k; Rk=(R+F)*k; sand=2; w=.75; X,Y,Z=E+.75,Rk+sand,Rk+sand
mold=[box("Sand",(-X,-Y,-Z),(X,Y,Z)),C("solid.combine",target="Sand",tools=["Pattern"],operation="cut",keep_tools=True,name="Pattern drawn"),
 C("solid.split_body",body="Sand",plane=dict(origin=[0,0,0],normal=[0,0,1]),keep_name_at=[(X-.2)*I,(Y-.2)*I,-I],body_names=["Cope sand"],name="Parting of the sand"),
 C("solid.split_body",body="Pattern",plane=dict(origin=[0,0,0],normal=[0,0,1]),keep_name_at=[0,0,-I],body_names=["Cope pattern"],name="Parting of the pattern"),
 cyl("Core",cr,cl,-cl/2,s=k)]
def frame(n,z0,z1): return [box(n,(-X-w,-Y-w,z0),(X+w,Y+w,z1)),box(n,(-X,-Y,z0-1),(X,Y,z1+1),"cut",n+" inside")]
fr=frame("Drag flask",-Z,0)+frame("Cope flask",0,Z)
for i,(x,y) in enumerate(((-X-w-.6,-1.2),(-X-w-.6,1.2),(X+w+.6,0)),1):   # three pins: closes one way only
    s=-1 if x<0 else 1; a,b=sorted((x-s*.7,x+s*.6))
    for n,z0,z1 in(("Drag flask",-1,0),("Cope flask",0,1)): fr.append(box(n,(a,y-.6,z0),(b,y+.6,z1),"join",f"{n} lug {i}"))
    pin=lambda n,r,z,h,op,t: C("solid.cylinder",radius=r*I,height=h*I,base=[x*I,y*I,z*I],axis="Z",operation=op,targets=[n],name=t)
    fr+=[pin("Cope flask",.26,-.1,1.2,"cut",f"Pin hole {i}"),pin("Drag flask",.25,-.01,.9,"join",f"Pin {i}")]
L=2*E; cb=[box("Core box",(-L/2-.75,-rb*k-.75,-rb*k-.75),(L/2+.75,rb*k+.75,0)),cyl("Core box",cr,cl,-cl/2,"cut","Core cavity",s=k)]
json.dump(casting,open("casting.json","w",newline="\n"),indent=1); json.dump(cb,open("corebox.json","w",newline="\n"),indent=1)
open("mold.json","w",newline="\n").write("[\n"+",\n".join(json.dumps(c) for c in pattern+mold+fr)+"\n]\n")   # one command per line, so the file stays under 400 lines
print("E",E,"X,Y,Z",X,Y,Z)
