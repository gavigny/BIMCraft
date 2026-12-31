p='crates/core/src/family/annotation.rs'
s=open(p,encoding='utf-8').read()
i=s.index("            PaperMark::Label { at: p, wrap, box_height, .. } => {"); j=s.index("            PaperMark::Fill { shape, .. } => shape.rings()",i)
s=s[:i]+"""            PaperMark::Label { at: p, height, text, wrap, box_height, align, valign, angle, .. } => {
                let _ = m;
                let wide = wrap.unwrap_or_else(|| {
                    super::lettering(text, P2(0.0, 0.0), *height, Align::Left).iter().flatten().fold(0.0, |w, q| w.max(q.0))
                });
                match box_height {
                    Some(tall) => text_box(*p, *align, *valign, wide, *tall, *angle).into_iter().for_each(&mut at),
                    None => {
                        at(*p);
                        at(P2(p.0 + wide, p.1 + height));
                    }
                }
            }
"""+s[j:]
open(p,'w',encoding='utf-8',newline='\n').write(s)
