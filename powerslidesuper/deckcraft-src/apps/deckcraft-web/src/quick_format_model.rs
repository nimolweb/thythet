//! Pure Bible formatting and background geometry.
use deckcraft_engine::model::{self,text::{Run,RunKind,Paragraph},Fill,ColorRef,Rgba};
use serde_json::{json,Value};
const HIDDEN:&str="PSS_HIDDEN_VERSE_V1";
pub(super) const NO_NUMBERS:&str="PSS_BIBLE_NO_NUMBERS";
pub(super) const FONT:&str="Khmer OS Battambang";
pub(super) const HEADING:&str="Khmer OS MoulLight";
pub(super) type Prefs=(bool,bool,bool,String);
pub(super) fn valid_color(s:&str)->bool{s.len()==7&&s.starts_with('#')&&s[1..].bytes().all(|b|b.is_ascii_hexdigit())}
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
    // The generator separates verse labels from the body with two spaces.
    (ws>=2 && plain.chars().count()>n+ws).then_some((n,ws))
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
    let text=p.text();
    let same=v["body"].as_str()==Some(text.as_str());
    if !same&&(prefix_len(p).is_some()||nonempty!=1||text.trim().is_empty()){return false;}
    prepend(p,runs);sl.tags.remove(i);true
}
pub(super) fn format_slide(sl:&mut model::Slide,p:&Prefs,verse:bool,heading:bool,visibility:bool)->bool{
    let Some(reference)=sl.name.strip_prefix("Bible · ").map(str::to_owned) else{return false};
    let mut changed=false;
    if sl.tags.iter().any(|(k,_)|k==HIDDEN) && (visibility||verse) {
        changed|=restore(sl);
    }
    let blocked=sl.tags.iter().any(|(k,_)|k==HIDDEN||k==NO_NUMBERS);
    // Preserve extra user-created text boxes. Generated slides have a single
    // verse body after the optional reference heading.
    let body_id=sl.shapes.iter().find(|sh|sh.text.as_ref().is_some_and(|b|b.text().trim()!=reference.trim())).map(|sh|sh.id);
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
        if blocked||Some(sh.id)!=body_id{continue;}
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
            if let Ok(value)=serde_json::to_string(&json!({"shape":id.0,"para":index,"runs":runs,"body":para.text()})){
                sl.tags.push((HIDDEN.into(),value));changed=true;
            }
        }
    }
    changed
}
pub(super) fn picture_geometry(image:f64,slide:f64,fit:u8)->([f64;4],[f64;4]){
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

#[cfg(test)]
mod tests {
    use super::*;
    fn slide(verses:&[&str])->model::Slide {
        let mut heading=model::Shape::default();heading.id=model::ShapeId(1);
        heading.text=Some(model::TextBody{paragraphs:vec![Paragraph::new("ម៉ាថាយ ១:១")],..Default::default()});
        let mut body=model::Shape::default();body.id=model::ShapeId(2);
        body.text=Some(model::TextBody{paragraphs:verses.iter().map(|v|Paragraph::new(v)).collect(),..Default::default()});
        model::Slide{name:"Bible · ម៉ាថាយ ១:១".into(),shapes:vec![heading,body],..Default::default()}
    }
    fn body(s:&model::Slide)->&model::TextBody{s.shapes[1].text.as_ref().unwrap()}
    #[test] fn hide_restore_roundtrip(){
        let mut s=slide(&["1  ២  original text"]);
        let mut p=(false,false,true,"#1677DD".into());
        assert!(format_slide(&mut s,&p,false,false,true));
        assert_eq!(body(&s).text(),"២  original text");
        assert!(s.tags.iter().any(|(k,_)|k==HIDDEN));
        let mut s:model::Slide=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        p.2=false;assert!(format_slide(&mut s,&p,false,false,true));
        assert_eq!(body(&s).text(),"1  ២  original text");
        assert!(!s.tags.iter().any(|(k,_)|k==HIDDEN));
    }
    #[test] fn multiple_and_unrelated_text(){
        let mut s=slide(&["1  first","2  second"]);
        let mut extra=model::Shape::default();extra.id=model::ShapeId(3);
        extra.text=Some(model::TextBody{paragraphs:vec![Paragraph::new("42  unrelated")],..Default::default()});
        s.shapes.push(extra.clone());
        let p=(true,true,true,"#FFCC00".into());
        assert!(format_slide(&mut s,&p,true,true,true));
        assert_eq!(body(&s).paragraphs[0].text(),"១  first");
        assert_eq!(body(&s).paragraphs[1].text(),"២  second");
        let props=&body(&s).paragraphs[0].runs[0].props;
        assert_eq!(props.font.as_deref(),Some(FONT));assert_eq!(props.bold,Some(true));assert_eq!(props.baseline,Some(0.3));
        assert_eq!(props.fill,Some(Fill::solid(ColorRef::rgb(Rgba::from_hex("#FFCC00").unwrap()))));
        assert_eq!(body(&s).paragraphs[0].runs[1].props,Default::default());
        assert_eq!(s.shapes[0].text.as_ref().unwrap().paragraphs[0].runs[0].props.font.as_deref(),Some(HEADING));
        assert_eq!(s.shapes[2],extra);assert!(!s.tags.iter().any(|(k,_)|k==HIDDEN));
    }
    #[test] fn no_numbers_and_non_bible(){
        let mut s=slide(&["42  a real number"]);s.tags.push((NO_NUMBERS.into(),"1".into()));
        let p=(true,false,true,"#1677DD".into());let before=s.clone();
        assert!(!format_slide(&mut s,&p,true,false,true));assert_eq!(s,before);
        s.name="Other slide".into();s.tags.clear();let before=s.clone();
        assert!(!format_slide(&mut s,&p,true,true,true));assert_eq!(s,before);
    }
    #[test] fn fit_geometry(){
        assert_eq!(picture_geometry(2.0,1.0,0),([0.25,0.0,0.25,0.0],[0.0;4]));
        assert_eq!(picture_geometry(2.0,1.0,1),([0.0;4],[0.0,0.25,0.0,0.25]));
        assert_eq!(picture_geometry(0.5,1.0,0),([0.0,0.25,0.0,0.25],[0.0;4]));
        assert_eq!(picture_geometry(0.5,1.0,1),([0.0;4],[0.25,0.0,0.25,0.0]));
        assert_eq!(picture_geometry(2.0,1.0,2),([0.0;4],[0.0;4]));
    }
}
