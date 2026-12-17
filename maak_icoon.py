import cairocffi as cairo, math
from PIL import Image
S=512
sf=cairo.ImageSurface(cairo.FORMAT_ARGB32,S,S); c=cairo.Context(sf)
def rr(x,y,w,h,r):
    c.new_sub_path(); c.arc(x+w-r,y+r,r,-math.pi/2,0); c.arc(x+w-r,y+h-r,r,0,math.pi/2)
    c.arc(x+r,y+h-r,r,math.pi/2,math.pi); c.arc(x+r,y+r,r,math.pi,1.5*math.pi); c.close_path()
g=cairo.LinearGradient(0,0,0,S); g.add_color_stop_rgb(0,0.11,0.14,0.20); g.add_color_stop_rgb(1,0.05,0.05,0.07)
rr(8,8,S-16,S-16,96); c.set_source(g); c.fill_preserve(); c.set_source_rgb(0.27,0.40,0.55); c.set_line_width(8); c.stroke()
# cirkel half wit / half zwart
cx,cy,R=S/2,S/2-10,170
c.arc(cx,cy,R,math.pi/2,1.5*math.pi); c.close_path(); c.set_source_rgb(0.97,0.97,0.98); c.fill()
c.arc(cx,cy,R,-math.pi/2,math.pi/2); c.close_path(); c.set_source_rgb(0.06,0.06,0.08); c.fill()
c.arc(cx,cy,R,0,2*math.pi); c.set_source_rgb(0.43,0.64,0.84); c.set_line_width(14); c.stroke()
# letters A in tegenkleur
c.select_font_face('DejaVu Sans',0,1); c.set_font_size(150)
def letter(x,col):
    c.set_source_rgb(*col); xb,yb,w,h,_,_=c.text_extents('A'); c.move_to(x-w/2-xb, cy+h/2); c.show_text('A')
letter(cx-80,(0.06,0.06,0.08)); letter(cx+80,(0.97,0.97,0.98))
# vinkje-badge
bx,by=cx+125,cy+150
c.arc(bx,by,58,0,2*math.pi); c.set_source_rgb(0.31,0.71,0.47); c.fill()
c.set_source_rgb(1,1,1); c.set_line_width(16); c.set_line_cap(1); c.set_line_join(1)
c.move_to(bx-26,by+2); c.line_to(bx-6,by+22); c.line_to(bx+28,by-20); c.stroke()
sf.write_to_png('assets/icon512.png')
im=Image.open('assets/icon512.png').convert('RGBA')
im.resize((256,256),Image.LANCZOS).save('assets/icon256.png'); im.resize((128,128),Image.LANCZOS).save('assets/icon128.png')
im.save('assets/icon.ico',format='ICO',sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
