//! Shared English catalog and conservative book matching. No browser dependencies.
pub const ENGLISH: &[(&str,&str)] = &[
    ("GEN", "Genesis"),
    ("EXO", "Exodus"),
    ("LEV", "Leviticus"),
    ("NUM", "Numbers"),
    ("DEU", "Deuteronomy"),
    ("JOS", "Joshua"),
    ("JDG", "Judges"),
    ("RUT", "Ruth"),
    ("1SA", "1 Samuel"),
    ("2SA", "2 Samuel"),
    ("1KI", "1 Kings"),
    ("2KI", "2 Kings"),
    ("1CH", "1 Chronicles"),
    ("2CH", "2 Chronicles"),
    ("EZR", "Ezra"),
    ("NEH", "Nehemiah"),
    ("EST", "Esther"),
    ("JOB", "Job"),
    ("PSA", "Psalms"),
    ("PRO", "Proverbs"),
    ("ECC", "Ecclesiastes"),
    ("SNG", "Song of Solomon"),
    ("ISA", "Isaiah"),
    ("JER", "Jeremiah"),
    ("LAM", "Lamentations"),
    ("EZK", "Ezekiel"),
    ("DAN", "Daniel"),
    ("HOS", "Hosea"),
    ("JOL", "Joel"),
    ("AMO", "Amos"),
    ("OBA", "Obadiah"),
    ("JON", "Jonah"),
    ("MIC", "Micah"),
    ("NAM", "Nahum"),
    ("HAB", "Habakkuk"),
    ("ZEP", "Zephaniah"),
    ("HAG", "Haggai"),
    ("ZEC", "Zechariah"),
    ("MAL", "Malachi"),
    ("MAT", "Matthew"),
    ("MRK", "Mark"),
    ("LUK", "Luke"),
    ("JHN", "John"),
    ("ACT", "Acts"),
    ("ROM", "Romans"),
    ("1CO", "1 Corinthians"),
    ("2CO", "2 Corinthians"),
    ("GAL", "Galatians"),
    ("EPH", "Ephesians"),
    ("PHP", "Philippians"),
    ("COL", "Colossians"),
    ("1TH", "1 Thessalonians"),
    ("2TH", "2 Thessalonians"),
    ("1TI", "1 Timothy"),
    ("2TI", "2 Timothy"),
    ("TIT", "Titus"),
    ("PHM", "Philemon"),
    ("HEB", "Hebrews"),
    ("JAS", "James"),
    ("1PE", "1 Peter"),
    ("2PE", "2 Peter"),
    ("1JN", "1 John"),
    ("2JN", "2 John"),
    ("3JN", "3 John"),
    ("JUD", "Jude"),
    ("REV", "Revelation"),
];
fn key(raw:&str)->String { raw.chars().filter(|c|c.is_ascii_alphanumeric()).map(|c|c.to_ascii_lowercase()).collect() }
fn aliases(id:&str)->&'static str {match id {
        "GEN" => "gn ge gen",
        "EXO" => "ex exod",
        "LEV" => "lv lev",
        "NUM" => "nm num",
        "DEU" => "dt deut deuter",
        "JOS" => "jos josh",
        "JDG" => "jdg judg",
        "RUT" => "ru rut",
        "1SA" => "1sam 1sa",
        "2SA" => "2sam 2sa",
        "1KI" => "1kgs 1kg",
        "2KI" => "2kgs 2kg",
        "1CH" => "1chr 1chron",
        "2CH" => "2chr 2chron",
        "NEH" => "neh",
        "EST" => "est",
        "PSA" => "ps psalm psalms",
        "PRO" => "pr prov",
        "ECC" => "eccles ecc",
        "SNG" => "song songs songofsongs sos",
        "ISA" => "is isa",
        "JER" => "jer",
        "LAM" => "lam",
        "EZK" => "ezek",
        "DAN" => "dan",
        "HOS" => "hos",
        "OBA" => "obad",
        "MIC" => "mic",
        "NAM" => "nah",
        "HAB" => "hab",
        "ZEP" => "zeph",
        "HAG" => "hag",
        "ZEC" => "zech",
        "MAL" => "mal",
        "MAT" => "mt matt mat",
        "MRK" => "mk mar mrk",
        "LUK" => "lk luk lu",
        "JHN" => "jn joh jhn",
        "ACT" => "ac acts",
        "ROM" => "ro rom",
        "1CO" => "1cor 1co",
        "2CO" => "2cor 2co",
        "GAL" => "gal",
        "EPH" => "eph",
        "PHP" => "phil php",
        "COL" => "col",
        "1TH" => "1thess 1th",
        "2TH" => "2thess 2th",
        "1TI" => "1tim 1ti",
        "2TI" => "2tim 2ti",
        "PHM" => "phlm philem",
        "HEB" => "heb",
        "JAS" => "jas jam",
        "1PE" => "1pet 1pe",
        "2PE" => "2pet 2pe",
        "1JN" => "1john 1jn",
        "2JN" => "2john 2jn",
        "3JN" => "3john 3jn",
        "REV" => "rev re",
        _=>"",
}}
fn distance(a:&str,b:&str)->usize {
    let a=a.as_bytes();let b=b.as_bytes();let mut d=vec![vec![0usize;b.len()+1];a.len()+1];
    for i in 0..=a.len(){d[i][0]=i;}for j in 0..=b.len(){d[0][j]=j;}
    for i in 1..=a.len(){for j in 1..=b.len(){let mut v=(d[i-1][j]+1).min(d[i][j-1]+1).min(d[i-1][j-1]+usize::from(a[i-1]!=b[j-1]));if i>1&&j>1&&a[i-1]==b[j-2]&&a[i-2]==b[j-1]{v=v.min(d[i-2][j-2]+1);}d[i][j]=v;}}d[a.len()][b.len()]
}
pub fn candidates(raw:&str)->Vec<(&'static str,&'static str,usize)> {
    if raw.chars().any(|c|!c.is_ascii()) {return vec![];}
    let q=key(raw);if q.is_empty()||q.len()>60{return vec![];}
    let number=q.as_bytes().first().copied().filter(|c|c.is_ascii_digit());
    let mut out=Vec::new();
    for &(id,name) in ENGLISH {
        let n=key(name);let code=id.to_ascii_lowercase();
        let digit=n.as_bytes().first().copied().filter(|c|c.is_ascii_digit());
        if number.is_some()&&number!=digit{continue;}
        let bare=n.trim_start_matches(|c:char|c.is_ascii_digit());
        let score=if q==n||q==code||aliases(id).split_whitespace().any(|x|x==q){Some(0)}
        else if n.starts_with(&q)||code.starts_with(&q)||aliases(id).split_whitespace().any(|x|x.starts_with(&q)){Some(1)}
        else if number.is_none()&&digit.is_some()&&bare.starts_with(&q){Some(1)}
        else if number==digit&&q.len()>=4 {
            let d=distance(&q,&n);
            if d<=2 {Some(2+d)} else if q.starts_with(&n)&&q.len()-n.len()<=3 {Some(6)} else {None}
        }else{None};
        if let Some(score)=score{out.push((id,name,score));}
    }
    out.sort_by_key(|x|x.2);out
}
pub fn resolve(raw:&str)->Option<&'static str>{
    let q=key(raw);let list=candidates(raw);let &(id,_,score)=list.first()?;
    if list.iter().skip(1).any(|x|x.2==score){return None;}
    if score==0 || (score==1&&q.len()>=3&&!(id.as_bytes()[0].is_ascii_digit()&&!q.as_bytes()[0].is_ascii_digit())) || (score==3&&q.len()>=4) {Some(id)}else{None}
}
#[cfg(test)] mod tests{use super::*;
#[test]fn all_books_and_safe_guesses(){assert_eq!(ENGLISH.len(),66);for &(id,n) in ENGLISH{assert_eq!(resolve(n),Some(id),"{n}");assert_eq!(resolve(id),Some(id),"{id}");}for (q,id) in [("Deuter","DEU"),("Joshua","JOS"),("Judg","JDG"),("1 Samuel","1SA"),("2 Samuel","2SA"),("Jhon","JHN"),("Matt","MAT")]{assert_eq!(resolve(q),Some(id),"{q}");}assert_eq!(resolve("Sam"),None);assert_eq!(resolve("Ruthsdf"),None);assert_eq!(candidates("Ruthsdf").first().map(|x|x.0),Some("RUT"));let sam=candidates("Sam");assert!(sam.iter().any(|x|x.0=="1SA")&&sam.iter().any(|x|x.0=="2SA"));}
}
