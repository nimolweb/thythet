//! Compact, theme-aware color dialog with independent persistent histories.
#[path = "quick_color_model.rs"]
mod color_model;
use color_model::*;
use egui::{Color32,Context,Pos2,Rect,Stroke,Vec2};
use std::{cell::RefCell,rc::Rc};
use wasm_bindgen::{JsCast,JsValue};

thread_local!{static PICKER:RefCell<Picker>=RefCell::new(Picker::default());}
fn storage()->Option<web_sys::Storage>{web_sys::window()?.local_storage().ok().flatten()}
fn history_key(heading:bool)->&'static str{if heading{"pss-heading-recent-colors-v1"}else{"pss-verse-recent-colors-v1"}}
fn history(heading:bool)->Vec<String>{
    storage().and_then(|s|s.get_item(history_key(heading)).ok().flatten())
        .and_then(|v|serde_json::from_str::<Vec<String>>(&v).ok()).unwrap_or_default()
        .into_iter().filter(|v|parse_hex(v).is_some()).take(8).collect()
}
pub(super) fn remember(heading:bool,value:&str){
    let mut values=history(heading);recent_add(&mut values,value);
    if let (Some(s),Ok(json))=(storage(),serde_json::to_string(&values)){let _=s.set_item(history_key(heading),&json);}
}
pub(super) fn is_open()->bool{PICKER.with(|p|p.borrow().target.is_some())}
pub(super) fn poll(ctx:&Context,verse:&str,heading:&str)->Option<(bool,String)>{
    let target=ctx.data_mut(|d|d.remove_temp::<bool>(egui::Id::new("pss-more-colors")));
    PICKER.with(|p|{
        let mut picker=p.borrow_mut();
        if let Some(target)=target{picker.start(target,if target{heading}else{verse});}
        picker.ui(ctx)
    })
}
type Sample=Rc<RefCell<Option<Result<String,String>>>>;
#[derive(Default)]
struct Picker{
    target:Option<bool>,hsv:[f32;3],hex_text:String,original:String,status:String,
    recent:Vec<String>,pending:Sample,sampling:bool,
}
fn rgb_color(rgb:[u8;3])->Color32{Color32::from_rgb(rgb[0],rgb[1],rgb[2])}
fn eye_constructor()->Option<js_sys::Function>{
    let win=web_sys::window()?;
    js_sys::Reflect::get(win.as_ref(),&JsValue::from_str("EyeDropper")).ok()?.dyn_into().ok()
}
fn color_tile(ui:&mut egui::Ui,code:&str,size:f32)->egui::Response{
    let (r,response)=ui.allocate_exact_size(Vec2::splat(size),egui::Sense::click());
    ui.painter().rect_filled(r,3.0,rgb_color(parse_hex(code).unwrap_or([0;3])));
    ui.painter().rect_stroke(r,3.0,Stroke::new(1.0,Color32::GRAY),egui::StrokeKind::Inside);
    response.on_hover_text(code)
}
impl Picker{
    fn start(&mut self,heading:bool,value:&str){
        self.target=Some(heading);self.original=value.to_owned();self.status.clear();
        self.recent=history(heading);self.pending=Rc::new(RefCell::new(None));self.sampling=false;
        self.set_rgb(parse_hex(value).unwrap_or(if heading{[34;3]}else{[22,119,221]}));
    }
    fn rgb(&self)->[u8;3]{let [h,s,v]=self.hsv;hsv_to_rgb(h,s,v)}
    fn sync_hex(&mut self){self.hex_text=hex(self.rgb());}
    fn set_rgb(&mut self,rgb:[u8;3]){self.hsv=rgb_to_hsv(rgb);self.hex_text=hex(rgb);}
    fn pick_screen(&mut self,ctx:&Context){
        if self.sampling{return;}
        let result=(||->Result<JsValue,JsValue>{
            let constructor=eye_constructor().ok_or_else(||JsValue::from_str("Eyedropper unavailable in this browser"))?;
            let picker=js_sys::Reflect::construct(&constructor,&js_sys::Array::new())?;
            let open=js_sys::Reflect::get(&picker,&JsValue::from_str("open"))?.dyn_into::<js_sys::Function>()?;
            open.call0(&picker)
        })();
        match result{
            Ok(promise)=>{
                self.sampling=true;self.status="Select a color on your screen…".into();
                let pending=self.pending.clone();let ctx=ctx.clone();
                wasm_bindgen_futures::spawn_local(async move{
                    let result=match wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&promise)).await{
                        Ok(value)=>js_sys::Reflect::get(&value,&JsValue::from_str("sRGBHex")).ok().and_then(|x|x.as_string()).filter(|s|parse_hex(s).is_some()).ok_or_else(||"No valid color returned".to_owned()),
                        Err(_)=>Err("Color sampling cancelled or unavailable".into()),
                    };
                    *pending.borrow_mut()=Some(result);ctx.request_repaint();
                });
            }
            Err(_)=>self.status="Screen eyedropper unavailable here. Use the gradient, HEX or RGB.".into(),
        }
    }
    fn gradient(&mut self,ui:&mut egui::Ui,width:f32,height:f32){
        let (rect,hit)=ui.allocate_exact_size(Vec2::new(width,height),egui::Sense::click_and_drag());
        if (hit.clicked()||hit.dragged())&&let Some(pos)=hit.interact_pointer_pos(){
            self.hsv[1]=((pos.x-rect.left())/rect.width()).clamp(0.0,1.0);
            self.hsv[2]=(1.0-(pos.y-rect.top())/rect.height()).clamp(0.0,1.0);self.sync_hex();
        }
        // A dense mesh interpolates continuously across the full saturation/value plane.
        let mut mesh=egui::Mesh::default();let n=16u32;
        for y in 0..=n{for x in 0..=n{
            let s=x as f32/n as f32;let v=1.0-y as f32/n as f32;
            mesh.colored_vertex(Pos2::new(rect.left()+s*rect.width(),rect.top()+(1.0-v)*rect.height()),rgb_color(hsv_to_rgb(self.hsv[0],s,v)));
        }}
        for y in 0..n{for x in 0..n{let i=y*(n+1)+x;mesh.add_triangle(i,i+1,i+n+1);mesh.add_triangle(i+1,i+n+2,i+n+1);}}
        ui.painter().add(egui::Shape::mesh(mesh));
        let center=Pos2::new(rect.left()+self.hsv[1]*rect.width(),rect.bottom()-self.hsv[2]*rect.height());
        ui.painter().circle_stroke(center,5.5,Stroke::new(2.5,Color32::BLACK));ui.painter().circle_stroke(center,5.5,Stroke::new(1.3,Color32::WHITE));
    }
    fn hue(&mut self,ui:&mut egui::Ui,width:f32){
        let (rect,hit)=ui.allocate_exact_size(Vec2::new(width,14.0),egui::Sense::click_and_drag());
        if (hit.clicked()||hit.dragged())&&let Some(pos)=hit.interact_pointer_pos(){
            self.hsv[0]=((pos.x-rect.left())/rect.width()).clamp(0.0,0.99999);self.sync_hex();
        }
        let mut mesh=egui::Mesh::default();
        for i in 0..=6u32{
            let h=i as f32/6.0;let x=rect.left()+h*rect.width();let color=rgb_color(hsv_to_rgb(h,1.0,1.0));
            mesh.colored_vertex(Pos2::new(x,rect.top()),color);mesh.colored_vertex(Pos2::new(x,rect.bottom()),color);
            if i>0{let j=(i-1)*2;mesh.add_triangle(j,j+1,j+2);mesh.add_triangle(j+1,j+2,j+3);}
        }
        ui.painter().add(egui::Shape::mesh(mesh));
        let x=rect.left()+self.hsv[0]*rect.width();let marker=Rect::from_center_size(Pos2::new(x,rect.center().y),Vec2::new(6.0,18.0));
        ui.painter().rect_stroke(marker,2.0,Stroke::new(2.0,Color32::BLACK),egui::StrokeKind::Inside);
        ui.painter().rect_stroke(marker.shrink(1.0),1.0,Stroke::new(1.0,Color32::WHITE),egui::StrokeKind::Inside);
    }
    fn ui(&mut self,ctx:&Context)->Option<(bool,String)>{
        let heading=self.target?;
        let sample=self.pending.borrow_mut().take();
        if let Some(result)=sample{self.sampling=false;match result{Ok(value)=>{if let Some(rgb)=parse_hex(&value){self.set_rgb(rgb);self.status.clear();}},Err(e)=>self.status=e}}
        let mut open=true;let mut apply=false;let mut cancel=false;
        let viewport=ctx.content_rect();let width=280.0_f32.min((viewport.width()-36.0).max(180.0));
        let gradient_height=(viewport.height()-230.0).clamp(65.0,140.0);
        egui::Window::new(if heading{"More Colors — Heading"}else{"More Colors — Verse"}).id(egui::Id::new("pss-more-colors-window"))
            .open(&mut open).collapsible(false).resizable(false).default_width(width).min_width(width)
            .anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui|{
            ui.set_width(width);ui.spacing_mut().item_spacing=Vec2::new(5.0,6.0);
            self.gradient(ui,width,gradient_height);self.hue(ui,width);
            ui.horizontal(|ui|{
                let code=hex(self.rgb());let _=color_tile(ui,&code,26.0);
                ui.label("HEX");
                if ui.add_sized(Vec2::new(76.0,22.0),egui::TextEdit::singleline(&mut self.hex_text)).changed(){
                    if let Some(rgb)=parse_hex(&self.hex_text){self.hsv=rgb_to_hsv(rgb);}
                }
                let supported=eye_constructor().is_some();
                if ui.add_enabled(supported&&!self.sampling,egui::Button::new("Eyedropper")).on_hover_text(if supported{"Pick a color from the screen"}else{"Screen eyedropper is not supported by this browser"}).clicked(){self.pick_screen(ctx);}
            });
            ui.horizontal(|ui|{
                let mut rgb=self.rgb();let mut changed=false;
                for (i,label) in ["R","G","B"].into_iter().enumerate(){
                    ui.label(label);changed|=ui.add(egui::DragValue::new(&mut rgb[i]).range(0..=255).speed(1)).changed();
                }
                if changed{self.set_rgb(rgb);}
            });
            ui.label(egui::RichText::new("Recent colors").small().weak());
            ui.horizontal_wrapped(|ui|{
                let recent=self.recent.clone();
                for value in recent{if color_tile(ui,&value,21.0).clicked(){if let Some(rgb)=parse_hex(&value){self.set_rgb(rgb);}}}
                if self.recent.is_empty(){ui.label(egui::RichText::new("No recent colors").small().weak());}
            });
            if !self.status.is_empty(){ui.label(egui::RichText::new(&self.status).small());}
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                if ui.small_button("Reset default").clicked(){self.set_rgb(if heading{[34;3]}else{[22,119,221]});}
                cancel=ui.button("Cancel").clicked();
                let valid=parse_hex(&self.hex_text).is_some()&&!self.sampling;
                let blue=Color32::from_rgb(22,119,221);
                apply=ui.add_enabled(valid,egui::Button::new(egui::RichText::new("Apply").color(Color32::WHITE)).fill(blue)).clicked();
            });
            });
        if apply{
            let code=hex(parse_hex(&self.hex_text)?);
            remember(heading,&code);self.target=None;return Some((heading,code));
        }
        if !open||cancel{self.target=None;self.pending=Rc::new(RefCell::new(None));self.sampling=false;}
        None
    }
}
