use std::fs::File;
use std::io::{Read,Write};
use std::io;
use utf8_read::Reader;
use std::io::BufWriter;
use std::io::BufReader;

pub fn leitura_texto(arq:String) -> io::Result<String> {
    let fs = File::open(arq)?;
    let mut buf = Reader::new(&fs);
    let conteudo = buf.into_iter(); 
    let mut res = String::new();

    for r in conteudo {
        let c = r.expect("leitura_texto:Erro na leitura de arquivo de entrada");
        res.push(c);
    }
    Ok(res)
}


pub fn escrita_texto(arq:String, texto:&String) -> io::Result<()> {
    let fs = File::create(arq)?;
    let mut buffer = BufWriter::new(fs);
    buffer.write_all(texto.as_bytes())?;
    buffer.flush()?;
    Ok(())
}
