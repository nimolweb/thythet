//! Quick Bible formatting. Only generated Bible slides are targeted.
use deckcraft_engine::model::{self, text::{Run, RunKind, Paragraph}, Background, Fill, ColorRef, Rgba};
use deckcraft_ui_egui::SlideApp;
use std::{cell::RefCell, rc::Rc, sync::Arc};
use serde_json::{json, Value};
use egui::{Color32, Context, TextureHandle, Vec2};

const PREF: &str = "powerslidesuper-quick-format-v1";
const HIDDEN: &str = "PSS_HIDDEN_VERSE_V1";
const FONT: &str = "Khmer OS Battambang";
const HEADING: &str = "Khmer OS MoulLight";
type Prefs = (bool,bool,bool,String);
fn default_prefs()->Prefs {(false,false,true,"#1677DD".into())}
fn valid_color(s:&str)->bool {s.len()==7 && s.starts_with('#') && s[1..].bytes().all(|b|b.is_ascii_hexdigit())}
fn load_prefs()->Prefs {
    web_sys::window().and_then(|w|w.local_storage().ok().flatten())
      .and_then(|s|s.get_item(PREF).ok().flatten())
      .and_then(|s|serde_json::from_str::<Prefs>(&s).ok())
      .filter(|p|valid_color(&p.3)).unwrap_or_else(default_prefs)
}
thread_local! {
    static PREFS: RefCell<Prefs> = RefCell::new(load_prefs());
    static BACKGROUND: RefCell<BackgroundDialog> = RefCell::new(BackgroundDialog::default());
}
fn prefs()->Prefs {PREFS.with(|p|p.borrow().clone())}
fn save(p:&Prefs){
    PREFS.with(|slot|*slot.borrow_mut()=p.clone());
    if let Some(s)=web_sys::window().and_then(|w|w.local_storage().ok().flatten()){
        if let Ok(v)=serde_json::to_string(p){let _=s.set_item(PREF,&v);}
    }
}
pub(super) fn prepare(ctx:&Context){
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("pss-quick-format-prefs"),prefs()));
}
fn font_props(p:&mut model::text::RunProps,family:&str){
    p.font=Some(family.into());p.font_cs=Some(family.into());p.font_ea=Some(family.into());
}
fn style_number(run:&mut Run,color:&str){
    font_props(&mut run.props,FONT);run.props.bold=Some(true);run.props.baseline=Some(0.3);
    if let Some(c)=Rgba::from_hex(color){run.props.fill=Some(Fill::solid(ColorRef::rgb(c)));}
    run.text=run.text.chars().map(|c|if c.is_ascii_digit(){char::from_u32('០' as u32+c as u32-'0' as u32).unwrap_or(c)}else{c}).collect();
}
// Only leading digits followed by spaces in a generated Bible body are verse numbers.
fn prefix_len(p:&Paragraph)->Option<(usize,usize)>{
    let plain=p.text();
    let n=plain.chars().take_while(|c|c.is_ascii_digit()||('០'..='៩').contains(c)).count();
    if n==0{return None;}
    let ws=plain.chars().skip(n).take_while(|c|*c==' '||*c=='\u{a0}').count();
    (ws>0 && plain.chars().count()>n+ws).then_some((n,ws))
}
// Split at Unicode character boundaries, preserving every run's original properties.
fn take_prefix(p:&mut Paragraph,mut n:usize)->Vec<Run>{
    let mut removed=Vec::new();
    while n>0 && !p.runs.is_empty(){
        let run=&p.runs[0];
        if run.kind!=RunKind::Text {break;}
        let len=run.text.chars().count();
        if len<=n {n-=len;removed.push(p.runs.remove(0));}
        else {
            let byte=run.text.char_indices().nth(n).map(|(i,_)|i).unwrap_or(run.text.len());
            let mut first=run.clone();first.text.truncate(byte);
            p.runs[0].text=run.text[byte..].to_owned();removed.push(first);break;
        }
    }
    removed
}
fn prepend(p:&mut Paragraph,mut runs:Vec<Run>){runs.append(&mut p.runs);p.runs=runs;}
fn restore(sl:&mut model::Slide)->bool{
    let Some(i)=sl.tags.iter().position(|(k,_)|k==HIDDEN) else{return false};
    let Ok(v)=serde_json::from_str::<Value>(&sl.tags[i].1) else{return false};
    let Some(id)=v["shape"].as_u64().and_then(|n|u32::try_from(n).ok()) else{return false};
    let Some(index)=v["para"].as_u64().and_then(|n|usize::try_from(n).ok()) else{return false};
    let Ok(runs)=serde_json::from_value::<Vec<Run>>(v["runs"].clone()) else{return false};
    let Some(body)=sl.shape_mut(model::ShapeId(id)).and_then(|s|s.text.as_mut()) else{return false};
    // Restore to the same paragraph; if it was edited, still restore only
    // when it is the sole nonempty paragraph and does not already start with a number.
    let nonempty=body.paragraphs.iter().filter(|p|!p.text().trim().is_empty()).count();
    let Some(p)=body.paragraphs.get_mut(index) else{return false};
    if prefix_len(p).is_some(){return false;}
    if nonempty!=1 || p.text().trim().is_empty(){return false;}
    prepend(p,runs);sl.tags.remove(i);true
}
fn format_slide(sl:&mut model::Slide,p:&Prefs,verse:bool,heading:bool,visibility:bool)->bool{
    let Some(reference)=sl.name.strip_prefix("Bible · ").map(str::to_owned) else{return false};
    let mut changed=false;
    if sl.tags.iter().any(|(k,_)|k==HIDDEN) && (visibility||verse) {
        changed|=restore(sl);
    }
    let mut candidates=Vec::new();let mut paragraphs=0;
    for sh in &mut sl.shapes{
        let Some(body)=sh.text.as_mut() else{continue};
        // Exact reference text identifies the heading rather than shape order.
        if body.text().trim()==reference.trim(){
            if heading && p.1{
                for para in &mut body.paragraphs {
                    font_props(&mut para.def_props,HEADING);
                    for run in &mut para.runs {font_props(&mut run.props,HEADING);}
                }
                changed=true;
            }
            continue;
        }
        for (i,para) in body.paragraphs.iter_mut().enumerate(){
            if !para.text().trim().is_empty(){paragraphs+=1;}
            if let Some((n,ws))=prefix_len(para){
                // Non-text runs before the prefix are not safe to modify.
                if para.runs.iter().take_while(|r|r.kind==RunKind::Text).map(|r|r.text.chars().count()).sum::<usize>()<n+ws{continue;}
                if verse&&p.0{
                    let mut runs=take_prefix(para,n);
                    for r in &mut runs {style_number(r,&p.3);}
                    prepend(para,runs);changed=true;
                }
                candidates.push((sh.id,i,n+ws));
            }
        }
    }
    // Hide only a definite single-verse body. Store the exact original runs
    // in PPTX-compatible slide tags, so both saving and Undo preserve recovery.
    if (visibility||verse)&&p.2 && candidates.len()==1 && paragraphs==1 && !sl.tags.iter().any(|(k,_)|k==HIDDEN){
        let (id,index,n)=candidates[0];
        if let Some(para)=sl.shape_mut(id).and_then(|s|s.text.as_mut()).and_then(|b|b.paragraphs.get_mut(index)){
            let runs=take_prefix(para,n);
            if let Ok(value)=serde_json::to_string(&json!({"shape":id.0,"para":index,"runs":runs})){
                sl.tags.push((HIDDEN.into(),value));changed=true;
            }
        }
    }
    changed
}
fn apply(app:&mut SlideApp,p:&Prefs,verse:bool,heading:bool,visibility:bool,only_current:bool)->Result<usize,String>{
    let state=app.session.active().ok_or("No active presentation")?;
    let current=state.selection.slide;
    let mut updates=Vec::new();
    for (i,slide) in state.doc.slides.iter().enumerate(){
        if only_current&&i!=current{continue;}
        let mut next=(**slide).clone();
        if format_slide(&mut next,p,verse,heading,visibility){updates.push((i,next));}
    }
    let count=updates.len();if count==0{return Ok(0);}
    app.session.edit(|doc,_|{
        for (i,slide) in updates{doc.slides[i]=Arc::new(slide);}
        Ok(())
    }).map_err(|e|e.to_string())?;
    Ok(count)
}
// Called after the existing Bible generator finishes each Bible slide,
// within the generator's existing edit transaction when it has one.
pub(super) fn generated(app:&mut SlideApp)->Result<(),String>{
    let p=prefs();apply(app,&p,true,true,true,true).map(|_|())
}
pub(super) fn poll(ctx:&Context,app:&mut SlideApp){
    let event=ctx.data_mut(|d|d.remove_temp::<(bool,bool,bool,String)>(egui::Id::new("pss-quick-format-change")));
    if let Some(next)=event{
        let old=prefs();
        if valid_color(&next.3){
            let verse=(next.0&&!old.0)||next.3!=old.3;
            let heading=next.1&&!old.1;
            let visibility=next.2!=old.2;
            if verse||heading||visibility{
                if verse{super::request_selected_desktop_font(FONT);}
                if heading{super::request_selected_desktop_font(HEADING);}
                match app.grouped_undo("Quick Bible Formatting",|app|apply(app,&next,verse,heading,visibility,false)){
                    Ok(n)=>{save(&next);app.set_status(format!("Quick formatting: {n} Bible slide(s)."));}
                    Err(e)=>app.set_status(e),
                }
            }else{save(&next);}
        }
    }
    let open=ctx.data_mut(|d|d.remove_temp::<bool>(egui::Id::new("pss-quick-background"))).unwrap_or(false);
    BACKGROUND.with(|slot|{let mut bg=slot.borrow_mut();if open{
        bg.open=true;bg.uid=app.session.active().map(|d|d.uid).unwrap_or(0);
        bg.status.clear();
    }bg.ui(ctx,app);});
}
pub(super) fn background_open()->bool{BACKGROUND.with(|b|b.borrow().open)}
struct ImageChoice{bytes:Vec<u8>,name:String,width:u32,height:u32,preview:egui::ColorImage,mime:String}
fn decode(name:String,bytes:Vec<u8>)->Result<ImageChoice,String>{
    if bytes.len()>40*1024*1024{return Err("Image exceeds 40 MB".into());}
    let format=image::guess_format(&bytes).map_err(|e|e.to_string())?;
    let mime=match format {image::ImageFormat::Png=>"image/png",image::ImageFormat::Jpeg=>"image/jpeg",image::ImageFormat::WebP=>"image/webp",_=>return Err("Choose PNG, JPG or WebP".into())};
    let reader=image::ImageReader::with_format(std::io::Cursor::new(&bytes),format);
    let (w,h)=reader.into_dimensions().map_err(|e|e.to_string())?;
    if w==0||h==0||u64::from(w)*u64::from(h)>40_000_000{return Err("Image exceeds 40 megapixels".into());}
    let img=image::load_from_memory_with_format(&bytes,format).map_err(|e|e.to_string())?.thumbnail(900,600).to_rgba8();
    let preview=egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw());
    Ok(ImageChoice{bytes,name,width:w,height:h,preview,mime:mime.into()})
}
#[derive(Default)]
struct BackgroundDialog{
    open:bool,uid:u64,choice:Option<ImageChoice>,texture:Option<TextureHandle>,
    pending:Rc<RefCell<Option<Result<ImageChoice,String>>>>,busy:bool,fit:u8,status:String,
}
fn picture_geometry(image:f64,slide:f64,fit:u8)->([f64;4],[f64;4]){
    let mut crop=[0.0;4];let mut inset=[0.0;4];
    if fit==0 { // Fill: center-crop source.
        if image>slide{let n=(1.0-slide/image)/2.0;crop=[n,0.0,n,0.0];}
        else{let n=(1.0-image/slide)/2.0;crop=[0.0,n,0.0,n];}
    }else if fit==1{ // Fit: center the uncut picture inside the slide.
        if image>slide{let n=(1.0-slide/image)/2.0;inset=[0.0,n,0.0,n];}
        else{let n=(1.0-image/slide)/2.0;inset=[n,0.0,n,0.0];}
    }
    (crop,inset)
}
impl BackgroundDialog{
    fn pick(&mut self,ctx:&Context){
        if self.busy{return;}self.busy=true;let pending=self.pending.clone();let ctx=ctx.clone();
        wasm_bindgen_futures::spawn_local(async move{
            let result=match rfd::AsyncFileDialog::new().add_filter("Background images",&["png","jpg","jpeg","webp"]).pick_file().await{
                Some(file)=>decode(file.file_name(),file.read().await),None=>Err("Image selection cancelled".into())
            };
            *pending.borrow_mut()=Some(result);ctx.request_repaint();
        });
    }
    fn ui(&mut self,ctx:&Context,app:&mut SlideApp){
        let result=self.pending.borrow_mut().take();
        if let Some(result)=result{self.busy=false;match result{
            Ok(img)=>{self.texture=Some(ctx.load_texture("pss-background-preview",img.preview.clone(),egui::TextureOptions::LINEAR));self.choice=Some(img);self.status.clear();}
            Err(e)=>self.status=e,
        }}
        if !self.open{return;}
        let mut open=self.open;let mut apply=false;let mut remove=false;let mut cancel=false;
        let ratio=app.session.active().map(|d|d.doc.slide_size.w/d.doc.slide_size.h.max(1.0)).unwrap_or(16.0/9.0);
        let same_doc=app.session.active().is_some_and(|d|d.uid==self.uid);
        egui::Window::new("Insert Background").id(egui::Id::new("pss-background-dialog")).open(&mut open)
          .resizable(false).collapsible(false).default_width(340.0).show(ctx,|ui|{
            if ui.add_enabled(!self.busy,egui::Button::new("Browse Image…")).clicked(){self.pick(ctx);}
            if let Some(img)=&self.choice{ui.label(&img.name);}else{ui.label("PNG, JPG or WebP");}
            if self.busy{ui.spinner();}
            ui.label("Preview");
            let (r,_)=ui.allocate_exact_size(Vec2::new(320.0,(320.0/ratio as f32).clamp(90.0,240.0)),egui::Sense::hover());
            ui.painter().rect_filled(r,4.0,Color32::WHITE);
            if let (Some(img),Some(tex))=(&self.choice,&self.texture){
                let (c,f)=picture_geometry(f64::from(img.width)/f64::from(img.height),f64::from(r.width()/r.height()),self.fit);
                let dst=egui::Rect::from_min_max(egui::pos2(r.left()+r.width()*f[0] as f32,r.top()+r.height()*f[1] as f32),egui::pos2(r.right()-r.width()*f[2] as f32,r.bottom()-r.height()*f[3] as f32));
                let uv=egui::Rect::from_min_max(egui::pos2(c[0] as f32,c[1] as f32),egui::pos2(1.0-c[2] as f32,1.0-c[3] as f32));
                ui.painter().image(tex.id(),dst,uv,Color32::WHITE);
            }
            ui.horizontal(|ui|{ui.radio_value(&mut self.fit,0,"Fill");ui.radio_value(&mut self.fit,1,"Fit");ui.radio_value(&mut self.fit,2,"Stretch");});
            ui.label("Apply to all slides");
            if !same_doc{ui.label("Presentation changed. Reopen this dialog.");}
            if !self.status.is_empty(){ui.label(&self.status);}
            ui.horizontal(|ui|{
                remove=ui.add_enabled(same_doc,egui::Button::new("Remove Background")).clicked();
                cancel=ui.button("Cancel").clicked();
                apply=ui.add_enabled(same_doc&&self.choice.is_some()&&!self.busy,egui::Button::new("Apply to All")).clicked();
            });
        });
        self.open=open&&!cancel;
        if apply||remove{
            let choice=self.choice.as_ref();let fit=self.fit;
            let result=app.grouped_undo("Background for all slides",|app|{
                app.session.edit(|doc,_|{
                    let bg=if remove{None}else if let Some(img)=choice{
                        let (crop,fill_rect)=picture_geometry(f64::from(img.width)/f64::from(img.height),ratio,fit);
                        let Some(media)=doc.add_media(&img.name,&img.mime,img.bytes.clone()) else{return Ok(false)};
                        Some(Background::Fill{fill:Fill::Picture(model::style::PictureFill{
                            media,crop,mode:model::style::PictureMode::Stretch{fill_rect},..Default::default()
                        })})
                    }else{return Ok(false)};
                    for slide in &mut doc.slides{
                        let sl=Arc::make_mut(slide);
                        if !remove||matches!(&sl.background,Some(Background::Fill{fill:Fill::Picture(_)})){sl.background=bg.clone();}
                    }
                    Ok(true)
                }).map_err(|e|e.to_string()).and_then(|ok|if ok{Ok(())}else{Err("Could not store background image".into())})
            });
            match result{Ok(())=>{self.open=false;app.set_status("Background updated on all slides.".into());},Err(e)=>self.status=e}
        }
    }
}
