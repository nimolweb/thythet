//! Quick Bible formatting. Only generated Bible slides are targeted.
use deckcraft_engine::model::{self, Background, Fill};
#[path = "quick_format_model.rs"]
mod model_tools;
use model_tools::*;
#[path = "quick_color_picker.rs"]
mod color_picker;
use deckcraft_ui_egui::SlideApp;
use std::{cell::RefCell, rc::Rc, sync::Arc};
use egui::{Color32, Context, TextureHandle, Vec2};
#[path = "background_layout.rs"]
mod background_layout;
use background_layout::{preview_size, slide_rect, mode_width, footer_widths};

const PREF: &str = "powerslidesuper-quick-format-v1";
fn default_prefs()->Prefs {(false,false,true,"#1677DD".into(),"#222222".into())}
fn load_prefs()->Prefs {
    web_sys::window().and_then(|w|w.local_storage().ok().flatten())
      .and_then(|s|s.get_item(PREF).ok().flatten())
      .and_then(|s|serde_json::from_str::<Prefs>(&s).ok().or_else(||serde_json::from_str::<(bool,bool,bool,String)>(&s).ok().map(|p|(p.0,p.1,p.2,p.3,"#222222".into()))))
      .filter(|p|valid_color(&p.3)&&valid_color(&p.4)).unwrap_or_else(default_prefs)
}
thread_local! {
    static PREFS: RefCell<Prefs> = RefCell::new(load_prefs());
    static ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BACKGROUND: RefCell<BackgroundDialog> = RefCell::new(BackgroundDialog::default());
}
fn prefs()->Prefs {PREFS.with(|p|p.borrow().clone())}
fn save(p:&Prefs){
    let old=prefs();
    if old.3!=p.3{color_picker::remember(false,&p.3);}
    if old.4!=p.4{color_picker::remember(true,&p.4);}
    PREFS.with(|slot|*slot.borrow_mut()=p.clone());
    if let Some(s)=web_sys::window().and_then(|w|w.local_storage().ok().flatten()){
        if let Ok(v)=serde_json::to_string(p){let _=s.set_item(PREF,&v);}
    }
}
pub(super) fn set_enabled(on:bool){ENABLED.with(|v|v.set(on));}
pub(super) fn prepare(ctx:&Context){
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("pss-quick-format-prefs"),prefs()));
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
pub(super) fn generated(app:&mut SlideApp,numbered:bool,single:bool)->Result<(),String>{
    if !ENABLED.with(|v|v.get()){return Ok(());}
    let p=prefs();
    if p.0{super::request_selected_desktop_font(FONT);}
    if p.1{super::request_selected_desktop_font(HEADING);}
    app.session.edit(|doc,sel|{
        if let Some(sl)=doc.slides.get_mut(sel.slide){
            let sl=Arc::make_mut(sl);
            remember_reference(sl,single);
            if !numbered{sl.tags.push((NO_NUMBERS.into(),"1".into()));}
        }
        Ok(())
    }).map_err(|e|e.to_string())?;
    apply(app,&p,true,true,true,true).map(|_|())
}
pub(super) fn poll(ctx:&Context,app:&mut SlideApp){
    let mut event=ctx.data_mut(|d|d.remove_temp::<Prefs>(egui::Id::new("pss-quick-format-change")));
    let current=event.clone().unwrap_or_else(prefs);
    if let Some((heading,hex))=color_picker::poll(ctx,&current.3,&current.4){
        let mut next=current;
        if heading{next.1=true;next.4=hex;}else{next.0=true;next.3=hex;}
        event=Some(next);
    }
    if let Some(next)=event{
        let old=prefs();
        if valid_color(&next.3)&&valid_color(&next.4){
            let verse=next.0!=old.0||(next.0&&next.3!=old.3);
            let heading=next.1!=old.1||(next.1&&next.4!=old.4);
            let visibility=next.2!=old.2;
            if verse||heading||visibility{
                if verse&&next.0{super::request_selected_desktop_font(FONT);}
                if heading&&next.1{super::request_selected_desktop_font(HEADING);}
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
        bg.choice=None;bg.texture=None;bg.fit=0;
        bg.pending=Rc::new(RefCell::new(None));bg.busy=false;
    }bg.ui(ctx,app);});
}
pub(super) fn background_open()->bool{BACKGROUND.with(|b|b.borrow().open)}
pub(super) fn color_open()->bool{color_picker::is_open()}
pub(super) fn accept_drop(name:String,bytes:Vec<u8>,ctx:&Context){
    BACKGROUND.with(|b|{
        let mut b=b.borrow_mut();
        if b.open {
            b.busy=true;*b.pending.borrow_mut()=Some(decode(name,bytes));ctx.request_repaint();
        }
    });
}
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
        let ratio: f64=app.session.active().map(|d|f64::from(d.doc.slide_size.width)/f64::from(d.doc.slide_size.height).max(1.0)).unwrap_or(16.0/9.0);
        let same_doc=app.session.active().is_some_and(|d|d.uid==self.uid);
        let viewport=ctx.content_rect();
        let width=300.0_f32.min((viewport.width()-36.0).max(180.0));
        let max_preview=(viewport.height()-186.0).clamp(65.0,148.0);
        let preview=preview_size(width,ratio as f32,max_preview);
        egui::Window::new("Insert Background").id(egui::Id::new("pss-background-dialog-v118")).open(&mut open)
          .resizable(false).collapsible(false).default_width(width).min_width(width)
          .anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui|{
            ui.set_width(width);
            ui.spacing_mut().item_spacing=Vec2::new(5.0,6.0);
            ui.horizontal(|ui|{
                if ui.add_enabled(!self.busy,egui::Button::new("Browse Image").stroke(egui::Stroke::new(1.0,ui.visuals().widgets.inactive.bg_stroke.color))).clicked(){self.pick(ctx);}
                if self.busy{ui.spinner();}
                else if let Some(img)=&self.choice{
                    let name=img.name.chars().take(21).collect::<String>();
                    ui.add(egui::Label::new(egui::RichText::new(name).small()).truncate()).on_hover_text(&img.name);
                }else{ui.label(egui::RichText::new("No image selected").small().weak());}
            });
            {
                let (r,hit)=ui.allocate_exact_size(preview,egui::Sense::click());
                let edge=ui.visuals().widgets.inactive.bg_stroke.color;
                ui.painter().rect_filled(r,5.0,ui.visuals().faint_bg_color);
                if let (Some(img),Some(tex))=(&self.choice,&self.texture){
                    let r=slide_rect(r,ratio as f32);
                    ui.painter().rect_filled(r,4.0,Color32::WHITE);
                    let (c,f)=picture_geometry(f64::from(img.width)/f64::from(img.height),ratio,self.fit);
                    let dst=egui::Rect::from_min_max(egui::pos2(r.left()+r.width()*f[0] as f32,r.top()+r.height()*f[1] as f32),egui::pos2(r.right()-r.width()*f[2] as f32,r.bottom()-r.height()*f[3] as f32));
                    let uv=egui::Rect::from_min_max(egui::pos2(c[0] as f32,c[1] as f32),egui::pos2(1.0-c[2] as f32,1.0-c[3] as f32));
                    ui.painter().image(tex.id(),dst,uv,Color32::WHITE);
                }else{
                    let mid=r.center();let col=ui.visuals().weak_text_color();
                    let icon=egui::Rect::from_center_size(mid-Vec2::new(0.0,19.0),Vec2::new(24.0,19.0));
                    ui.painter().rect_stroke(icon,2.0,egui::Stroke::new(1.3,col),egui::StrokeKind::Inside);
                    ui.painter().circle_filled(icon.right_top()+Vec2::new(-6.0,5.0),2.0,col);
                    ui.painter().line(vec![icon.left_bottom()+Vec2::new(2.0,-2.0),icon.center(),icon.right_bottom()+Vec2::new(-2.0,-2.0)],egui::Stroke::new(1.2,col));
                    ui.painter().text(mid+Vec2::new(0.0,3.0),egui::Align2::CENTER_CENTER,"Drop image here",egui::FontId::proportional(12.0),col);
                    ui.painter().text(mid+Vec2::new(0.0,18.0),egui::Align2::CENTER_CENTER,"PNG, JPG, WebP",egui::FontId::proportional(10.0),col);
                }
                ui.painter().rect_stroke(r,5.0,egui::Stroke::new(1.0,edge),egui::StrokeKind::Inside);
                if hit.on_hover_text("Browse or drop an image").clicked(){self.pick(ctx);}
            }
            ui.horizontal(|ui|{
                let button_w=mode_width(width,ui.spacing().item_spacing.x);
                for (i,label) in [(0,"Fill"),(1,"Fit"),(2,"Stretch")]{
                    let active=self.fit==i;
                    let blue=Color32::from_rgb(22,119,221);
                    let button=egui::Button::new(if active{egui::RichText::new(label).color(Color32::WHITE)}else{egui::RichText::new(label)})
                        .fill(if active{blue}else{ui.visuals().widgets.inactive.weak_bg_fill})
                        .stroke(egui::Stroke::new(1.0,if active{blue}else{ui.visuals().widgets.inactive.bg_stroke.color}));
                    if ui.add_sized(Vec2::new(button_w,23.0),button).clicked(){self.fit=i;}
                }
            });
            ui.vertical_centered(|ui|{ui.label(egui::RichText::new("Apply background to all slides").small().weak());});
            if !same_doc{ui.label("Presentation changed. Reopen this dialog.");}
            if !self.status.is_empty(){ui.label(egui::RichText::new(&self.status).small());}
            ui.separator();
            ui.horizontal(|ui|{
                let (remove_w,space,cancel_w,apply_w)=footer_widths(width,ui.spacing().item_spacing.x);
                let height=24.0;
                let remove_button=egui::Button::new(egui::RichText::new("Remove").color(ui.visuals().error_fg_color));
                remove=ui.add_enabled_ui(same_doc,|ui|ui.add_sized(Vec2::new(remove_w,height),remove_button)).inner
                    .on_hover_text("Remove background images from all slides").clicked();
                // add_space consumes the flexible width; the three normal row gaps
                // are already accounted for by footer_widths.
                ui.allocate_exact_size(Vec2::new(space,1.0),egui::Sense::hover());
                cancel=ui.add_sized(Vec2::new(cancel_w,height),egui::Button::new("Cancel")).clicked();
                let enabled=same_doc&&self.choice.is_some()&&!self.busy;
                let button=egui::Button::new(egui::RichText::new("Apply to All").color(if enabled{Color32::WHITE}else{ui.visuals().weak_text_color()}))
                    .fill(if enabled{Color32::from_rgb(22,119,221)}else{ui.visuals().widgets.inactive.weak_bg_fill});
                apply=ui.add_enabled_ui(enabled,|ui|ui.add_sized(Vec2::new(apply_w,height),button)).inner.clicked();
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
            match result{Ok(())=>{self.open=false;app.set_status("Background updated on all slides.");},Err(e)=>self.status=e}
        }
    }
}
