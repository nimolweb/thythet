//! Pure HSV and recent-color model, shared by WASM picker and native tests.
pub(super) fn parse_hex(s:&str)->Option<[u8;3]>{
    if s.len()!=7||!s.starts_with('#')||!s[1..].bytes().all(|b|b.is_ascii_hexdigit()){return None;}
    let v=u32::from_str_radix(&s[1..],16).ok()?;
    Some([(v>>16) as u8,(v>>8) as u8,v as u8])
}
pub(super) fn hex(rgb:[u8;3])->String{format!("#{:02X}{:02X}{:02X}",rgb[0],rgb[1],rgb[2])}
pub(super) fn hsv_to_rgb(h:f32,s:f32,v:f32)->[u8;3]{
    let h=h.rem_euclid(1.0)*6.0;let s=s.clamp(0.0,1.0);let v=v.clamp(0.0,1.0);
    let c=v*s;let x=c*(1.0-(h.rem_euclid(2.0)-1.0).abs());let m=v-c;
    let rgb=match h as u8{0=>[c,x,0.0],1=>[x,c,0.0],2=>[0.0,c,x],3=>[0.0,x,c],4=>[x,0.0,c],_=>[c,0.0,x]};
    rgb.map(|a|((a+m)*255.0).round().clamp(0.0,255.0) as u8)
}
pub(super) fn rgb_to_hsv(rgb:[u8;3])->[f32;3]{
    let [r,g,b]=rgb.map(|x|f32::from(x)/255.0);let max=r.max(g).max(b);let min=r.min(g).min(b);let delta=max-min;
    let h=if delta==0.0{0.0}else if max==r{((g-b)/delta).rem_euclid(6.0)}else if max==g{(b-r)/delta+2.0}else{(r-g)/delta+4.0};
    [h/6.0,if max==0.0{0.0}else{delta/max},max]
}
pub(super) fn recent_add(recent:&mut Vec<String>,value:&str){
    let Some(rgb)=parse_hex(value) else{return};let value=hex(rgb);
    recent.retain(|x|parse_hex(x).is_some()&&!x.eq_ignore_ascii_case(&value));
    recent.insert(0,value);recent.truncate(8);
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn hex_validation_and_roundtrip(){
        assert_eq!(parse_hex("#1677dd"),Some([22,119,221]));
        for s in ["123456","#12","#GG0000","#1234567","#é1234"]{assert!(parse_hex(s).is_none());}
        assert_eq!(hex([22,119,221]),"#1677DD");
    }
    #[test] fn hsv_primary_colors_and_roundtrip(){
        for (h,rgb) in [(0.0,[255,0,0]),(1.0/6.0,[255,255,0]),(2.0/6.0,[0,255,0]),(3.0/6.0,[0,255,255]),(4.0/6.0,[0,0,255]),(5.0/6.0,[255,0,255])]{assert_eq!(hsv_to_rgb(h,1.0,1.0),rgb);}
        for r in [0,22,127,255]{for g in [0,119,128,255]{for b in [0,55,221,255]{let rgb=[r,g,b];let [h,s,v]=rgb_to_hsv(rgb);assert_eq!(hsv_to_rgb(h,s,v),rgb);}}}
        assert_eq!(hsv_to_rgb(0.2,0.0,1.0),[255;3]);assert_eq!(hsv_to_rgb(0.7,1.0,0.0),[0;3]);
    }
    #[test] fn recents_are_bounded_unique_and_independent(){
        let mut verse=vec![];let mut heading=vec![];
        for i in 0..12{recent_add(&mut verse,&format!("#0000{i:02X}"));}
        assert_eq!(verse.len(),8);recent_add(&mut verse,"#00000b");assert_eq!(verse.len(),8);
        assert_eq!(verse[0],"#00000B");
        recent_add(&mut heading,"#FF0000");assert_eq!(heading,vec!["#FF0000"]);
        assert!(!verse.contains(&heading[0]));recent_add(&mut heading,"invalid");assert_eq!(heading.len(),1);
    }
}
