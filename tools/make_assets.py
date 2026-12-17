#!/usr/bin/env python3
"""Generate assets/print.png, assets/demo.gif and assets/logo.svg (PIL)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC=(167, 139, 250); ACC2=(244, 114, 182); BG=(13, 10, 31)
def font(s,bold=True):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def rr(d,box,r,fill=None,outline=None,w=1): d.rounded_rectangle(box,radius=r,fill=fill,outline=outline,width=w)
def tooth(d,cx,cy,s,fill):
    d.ellipse([cx-s,cy-s*.8,cx+s,cy+s*.55],fill=fill)
    d.polygon([(cx-s*.75,cy+s*.2),(cx-s*.25,cy+s*.2),(cx-s*.45,cy+s)],fill=fill)
    d.polygon([(cx+s*.25,cy+s*.2),(cx+s*.75,cy+s*.2),(cx+s*.45,cy+s)],fill=fill)
def scene(Wd,H,t=0):
    im=Image.new("RGB",(Wd,H),BG); d=ImageDraw.Draw(im,"RGBA")
    for i in range(9):
        x=(i*173+t*40)%(Wd+200)-100
        d.ellipse([x,-120,x+320,200],fill=ACC+(18,))
    d.text((48,36),"ARA 1147",font=font(30),fill=ACC)
    d.text((48,74),"Oral Health Diary",font=font(52),fill=(240,248,246))
    d.text((48,140),"Every tooth has a story. Write it down.",font=font(24,False),fill=(185,205,201))
    cx,cy=Wd-300,300
    if "map"=="smile":
        d.arc([cx-230,cy-190,cx+230,cy+230],15,165,fill=ACC,width=14)
        for i in range(8):
            ang=math.radians(25+i*18.5); x=cx+205*math.cos(ang); y=cy+20+185*math.sin(ang)
            tooth(d,x,y,34,(245,252,250) if i%2==0 else ACC)
    elif "map"=="mirror":
        d.ellipse([cx-150,cy-210,cx+150,cy+210],fill=(225,245,242),outline=ACC,width=12)
        d.line([cx,cy+210,cx,cy+300],fill=ACC,width=16)
        tooth(d,cx,cy-10,80,(255,255,255)); d.ellipse([cx-95,cy-170,cx-30,cy-60],fill=(255,255,255,90))
    elif "map"=="map":
        for r in range(2):
            for i in range(8):
                x=cx-280+i*78; y=cy-90+r*170
                hot=(i*7+r*3)%5==0
                rr(d,[x,y,x+62,y+120],18,fill=(ACC if hot else (52,44,92)),outline=ACC2,w=2)
                d.text((x+12,y+42),str((r+1)*10+i+1),font=font(24),fill=(255,255,255))
    else:
        for i,(lab,done) in enumerate([("Brush",1),("Floss",1),("Paste",1),("Timer",0)]):
            y=cy-170+i*92; rr(d,[cx-260,y,cx+260,y+72],20,fill=(255,255,255,16),outline=ACC,w=2)
            rr(d,[cx-235,y+16,cx-195,y+56],8,fill=(ACC if done else None),outline=ACC,w=3)
            if done:
                d.line([cx-228,y+36,cx-218,y+48],fill=(10,30,28),width=5)
                d.line([cx-218,y+48,cx-202,y+24],fill=(10,30,28),width=5)
            d.text((cx-170,y+20),lab,font=font(28),fill=(240,248,246))
    labels=['Entries', 'Teeth tracked', 'Max intensity', 'Teeth worsening']; vals=['8', '3', '7', '1']
    for i in range(4):
        x=48+i*255; rr(d,[x,H-190,x+235,H-55],22,fill=(255,255,255,14),outline=(255,255,255,40),w=1)
        d.text((x+22,H-168),vals[i],font=font(44),fill=ACC)
        d.text((x+22,H-105),labels[i],font=font(19,False),fill=(185,205,201))
    if t: rr(d,[48,H-38,48+int((Wd-96)*t),H-26],6,fill=ACC2)
    return im
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    scene(1200,675).save(os.path.join(ROOT,"assets","print.png"))
    frames=[scene(800,450,t=i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    logo=('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">'
      '<rect width="120" height="120" rx="26" fill="#0b1c22"/>'
      '<path d="M35 30c8-8 18-4 25 0 7-4 17-8 25 0 9 9 6 24 2 38-3 12-6 26-13 26-8 0-7-20-14-20s-6 20-14 20c-7 0-10-14-13-26-4-14-7-29 2-38z" fill="#f4fbfa"/>'
      '<path d="M28 84q32 22 64 0" stroke="#a78bfa" stroke-width="7" fill="none" stroke-linecap="round"/>'
      '<circle cx="92" cy="26" r="9" fill="#f472b6"/></svg>\n')
    open(os.path.join(ROOT,"assets","logo.svg"),"w").write(logo)
    print("assets ok")
if __name__=="__main__": main()
