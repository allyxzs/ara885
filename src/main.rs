use ara885::{grafico, nucleo, web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 885 Projeção Mapeada — prédios virando tela, na sua máquina.

Uso:
  ara885 demo [--json]                 demonstração determinística (Ed. Aurora fictício)
  ara885 projetar <projeto.json> [--json] [--svg fachada.svg]
                                       mapeia zonas, storyboard, brilho e throw
  ara885 grafico [arquivo]             elevação da fachada da demo em SVG
  ara885 serve [--porta 8850]          fachada à noite em 127.0.0.1:8850
  ara885 --version | --help
";

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == nome).map(|p| p[1].clone())
}

fn imprimir(p: &nucleo::Projeto) -> Result<(), String> {
    let a = p.analisar()?;
    let f = &p.fachada;
    println!("{} · ambiente {}", p.nome, p.ambiente);
    println!("Fachada {:.0}x{:.0} m · {} andares · {} colunas · {:.0} janelas",
        f.largura_m, f.altura_m, f.andares, f.colunas, f.janelas().len());
    println!("Área total {:.0} m² · vidro {:.0} m² ({:.1}%) · parede {:.0} m² · canvas {}x{} px",
        f.area_total(), f.area_vidro(), f.cobertura_vidro_pct(), f.area_parede(),
        f.canvas_px().0, f.canvas_px().1);
    println!("Zonas mapeadas ({} · {:.0} m² · {:.1}% da fachada):",
        p.zonas.len(), a.area_projetada_m2, a.cobertura_pct);
    for z in &p.zonas {
        println!("  {:9} {:8} x={:.1} y={:.1} {:.1}x{:.1} m · {:.0} m² · {}x{} px · {}",
            z.nome, z.superficie, z.x, z.y, z.largura, z.altura, z.area(),
            z.px().0, z.px().1, z.conteudo);
    }
    println!("Storyboard ({} cenas · {:.0} s):", p.cenas.len(), a.duracao_total_s);
    for (c, ini) in p.cenas.iter().zip(p.inicios()) {
        println!("  {:5.1}s  {:18} {:5.1}s · {:8} · {:3}% · {}",
            ini, c.nome, c.duracao_s, c.transicao, c.intensidade_pct, c.zonas.join(" + "));
    }
    println!("Projetor {:.0} lm a {:.1} m (lente throw {:.2}, lente a {:.1} m do chão):",
        p.projetor.lumens, p.projetor.distancia_m, p.projetor.throw_ratio, p.projetor.altura_m);
    println!("  brilho {:.0} lux sobre a área (alvo {:.0}) → {} · lúmens necessários {:.0}",
        a.lux_resultante, a.lux_alvo, a.veredito_brilho, a.lumens_necessarios);
    println!("  imagem {:.1} m de largura · throw necessário {:.2} · distância ideal {:.1} m (desvio {:+.1}%) · subida {:.1}°",
        a.largura_imagem_m, a.throw_necessario, a.distancia_ideal_m,
        a.desvio_distancia_pct, a.angulo_subida_deg);
    for aviso in &a.avisos {
        println!("  ⚠ {aviso}");
    }
    Ok(())
}

fn escrever(arquivo: &str, conteudo: &str) -> Result<(), String> {
    if let Some(pasta) = std::path::Path::new(arquivo).parent() {
        if !pasta.as_os_str().is_empty() {
            std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(arquivo, conteudo).map_err(|e| e.to_string())
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let p = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::projeto_json(&p));
            } else {
                println!("ARA 885 · Projeção Mapeada — demo determinística (referência 2026-12-16)");
                imprimir(&p)?;
            }
        }
        Some("projetar") => {
            let arquivo = args.get(1).filter(|a| !a.starts_with("--"))
                .ok_or("uso: ara885 projetar <projeto.json> [--json] [--svg fachada.svg]")?;
            let texto = std::fs::read_to_string(arquivo)
                .map_err(|e| format!("não li {arquivo}: {e}"))?;
            let p = nucleo::projeto_de_json(&texto)?;
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::projeto_json(&p));
            } else {
                imprimir(&p)?;
            }
            if let Some(svg) = valor(&args, "--svg") {
                escrever(&svg, &grafico::fachada_svg(&p))?;
                println!("fachada SVG escrita em {svg}");
            }
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            escrever(&arquivo, &grafico::grafico_svg())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = valor(&args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(8850);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("--version") | Some("-V") => {
            println!("ARA 885 Projeção Mapeada {VERSAO}");
        }
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
