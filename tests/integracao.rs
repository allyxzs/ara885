use ara885::{grafico, nucleo, web};

fn perto(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} deveria estar perto de {b} (±{tol})");
}

#[test]
fn grade_de_janelas_da_demo() {
    let f = nucleo::demo().fachada;
    let js = f.janelas();
    assert_eq!(js.len(), 48); // 8 andares x 6 colunas
    perto(js[0].largura, 1.5, 1e-9); // vão 20/6 m x 45%
    perto(js[0].altura, 1.5, 1e-9); // pé-direito 3 m x 50%
    perto(js[0].x, (20.0 / 6.0 - 1.5) / 2.0, 1e-9);
    assert_eq!(js[47].andar, 8);
    assert_eq!(js[47].coluna, 6);
    perto(f.area_total(), 480.0, 1e-9);
    perto(f.area_vidro(), 108.0, 1e-9);
    perto(f.area_parede(), 372.0, 1e-9);
    perto(f.cobertura_vidro_pct(), 22.5, 1e-9);
    assert_eq!(f.canvas_px(), (640, 768));
}

#[test]
fn fachada_invalida_e_rejeitada() {
    let mut f = nucleo::demo().fachada;
    f.largura_m = 1.0;
    assert!(f.validar().is_err());
    f = nucleo::demo().fachada;
    f.andares = 0;
    assert!(f.validar().is_err());
}

#[test]
fn zonas_area_px_e_sobreposicao() {
    let p = nucleo::demo();
    perto(p.zonas[0].area(), 40.0, 1e-9);
    perto(p.zonas[1].area(), 80.0, 1e-9);
    assert_eq!(p.zonas[1].px(), (320, 256));
    assert!(p.zonas.iter().all(|z| z.dentro_da(&p.fachada)));
    perto(p.zonas[0].sobreposicao(&p.zonas[1]), 0.0, 1e-9);
    let mut outra = p.zonas[1].clone();
    outra.x = 10.0; // interseção de 5x8 com o painel
    perto(p.zonas[1].sobreposicao(&outra), 40.0, 1e-9);
}

#[test]
fn brilho_lumens_e_lux_sao_inversos() {
    perto(nucleo::lumens_para(148.0, 120.0), 33828.57, 0.1);
    perto(nucleo::lux_de(32000.0, 148.0), 113.51, 0.05);
    perto(nucleo::lux_de(nucleo::lumens_para(100.0, 220.0), 100.0), 220.0, 1e-9);
    assert_eq!(nucleo::lux_de(1000.0, 0.0), 0.0);
}

#[test]
fn vereditos_de_brilho() {
    assert_eq!(nucleo::veredito(130.0, 120.0), "forte");
    assert_eq!(nucleo::veredito(100.0, 120.0), "adequado");
    assert_eq!(nucleo::veredito(60.0, 120.0), "fraco");
    assert_eq!(nucleo::veredito(30.0, 120.0), "insuficiente");
    assert_eq!(nucleo::lux_alvo("noite").unwrap(), 120.0);
    assert_eq!(nucleo::lux_alvo("rua").unwrap(), 220.0);
    assert_eq!(nucleo::lux_alvo("entardecer").unwrap(), 450.0);
    assert!(nucleo::lux_alvo("meio-dia").is_err());
}

#[test]
fn throw_e_distancia_ideal() {
    perto(nucleo::distancia_ideal(1.6, 20.0), 32.0, 1e-9);
    perto(nucleo::distancia_ideal(0.8, 12.0), 9.6, 1e-9);
}

#[test]
fn demo_analise_valores_fixos() {
    let p = nucleo::demo();
    let a = p.analisar().unwrap();
    perto(a.area_projetada_m2, 148.0, 1e-9);
    perto(a.cobertura_pct, 30.833, 0.01);
    perto(a.lux_resultante, 113.51, 0.05);
    assert_eq!(a.veredito_brilho, "adequado");
    perto(a.lumens_necessarios, 33828.57, 0.1);
    perto(a.largura_imagem_m, 20.0, 1e-9);
    perto(a.throw_necessario, 1.6, 1e-9);
    perto(a.distancia_ideal_m, 32.0, 1e-9);
    perto(a.desvio_distancia_pct, 0.0, 1e-9);
    perto(a.angulo_subida_deg, 18.67, 0.05);
    perto(a.duracao_total_s, 42.0, 1e-9);
    assert!(a.avisos.is_empty(), "demo sem avisos: {:?}", a.avisos);
    assert_eq!(p.inicios(), vec![0.0, 8.0, 24.0, 36.0]);
}

#[test]
fn avisos_de_vidro_sobreposicao_e_brilho() {
    let mut p = nucleo::demo();
    p.zonas[1].superficie = "vidro".into();
    p.zonas[2].y = 9.0; // letreiro invade o painel
    p.projetor.lumens = 4000.0;
    p.projetor.distancia_m = 60.0;
    let a = p.analisar().unwrap();
    assert_eq!(a.veredito_brilho, "insuficiente");
    assert!(a.avisos.iter().any(|v| v.contains("vidro")), "{:?}", a.avisos);
    assert!(a.avisos.iter().any(|v| v.contains("sobrepõem")), "{:?}", a.avisos);
    assert!(a.avisos.iter().any(|v| v.contains("brilho")), "{:?}", a.avisos);
    assert!(a.avisos.iter().any(|v| v.contains("distância")), "{:?}", a.avisos);
}

#[test]
fn validacao_rejeita_zona_fora_e_cena_orfa() {
    let mut p = nucleo::demo();
    p.zonas[0].largura = 25.0;
    assert!(p.validar().unwrap_err().contains("fora da fachada"));
    let mut p = nucleo::demo();
    p.cenas[0].zonas = vec!["inexistente".into()];
    assert!(p.validar().unwrap_err().contains("inexistente"));
    let mut p = nucleo::demo();
    p.cenas[0].transicao = "giro".into();
    assert!(p.validar().is_err());
}

#[test]
fn projeto_padrao_proporcional() {
    let p = nucleo::projeto_padrao(
        nucleo::Fachada { largura_m: 40.0, altura_m: 30.0, andares: 10, colunas: 8 },
        nucleo::Projetor { lumens: 50000.0, distancia_m: 64.0, throw_ratio: 1.6, altura_m: 1.2 },
        "rua");
    let a = p.analisar().unwrap();
    assert_eq!(p.zonas.len(), 3);
    assert_eq!(p.cenas.len(), 3);
    perto(a.largura_imagem_m, 40.0, 1e-9);
    perto(a.distancia_ideal_m, 64.0, 1e-9);
    perto(a.duracao_total_s, 26.0, 1e-9);
}

#[test]
fn json_do_exemplo_le_e_analisa() {
    let texto = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/projeto.json")).unwrap();
    let p = nucleo::projeto_de_json(&texto).unwrap();
    assert_eq!(p.zonas.len(), 4);
    assert_eq!(p.cenas.len(), 4);
    let a = p.analisar().unwrap();
    perto(a.area_projetada_m2, 60.0 + 128.0 + 45.0 + 30.0, 1e-9);
    perto(a.duracao_total_s, 54.0, 1e-9);
    assert_eq!(a.lux_alvo, 220.0); // ambiente rua
}

#[test]
fn parser_json_basico_e_erros() {
    let v = nucleo::parse_json(r#"{"a":[1,2.5,"xé",true,null],"b":{"c":-3}}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(v.get("b").unwrap().get("c").unwrap().num(), Some(-3.0));
    assert!(nucleo::parse_json("{quebrado").is_err());
    assert!(nucleo::parse_json("[1,]").is_err());
    assert!(nucleo::projeto_de_json("{}").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(nucleo::projeto_json(&nucleo::demo()), nucleo::projeto_json(&nucleo::demo()));
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    let svg = grafico::grafico_svg();
    assert!(svg.contains("ARA 885"));
    assert!(svg.contains("storyboard"));
    assert!(svg.contains("cornija") && svg.contains("painel") && svg.contains("letreiro"));
    assert!(svg.contains("32000 lm"));
    let fachada = grafico::fachada_svg(&nucleo::demo());
    assert!(fachada.contains("projetor"));
    assert!(!fachada.contains("storyboard</text>"));
}

#[test]
fn api_health_demo_e_pagina() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara885\",\"porta\":8850}");
    let (status, tipo, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("application/json"));
    let v = nucleo::parse_json(&corpo).unwrap();
    assert_eq!(v.get("janelas").unwrap().lista().unwrap().len(), 48);
    assert_eq!(v.get("analise").unwrap().get("veredito_brilho").unwrap().txt(),
               Some("adequado"));
    let (status, tipo, pagina) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("text/html"));
    assert!(pagina.contains("PROJEÇÃO MAPEADA"));
    assert!(pagina.contains("projetor") && pagina.contains("calcada") || pagina.contains("calçada"));
    assert!(pagina.contains("/api/projetar"));
}

#[test]
fn api_post_parametros_simples() {
    let (status, _, corpo) = web::tratar("POST", "/api/projetar",
        r#"{"largura_m":40,"altura_m":30,"andares":10,"colunas":8,"lumens":50000,"distancia_m":64,"ambiente":"rua"}"#);
    assert_eq!(status, 200);
    let v = nucleo::parse_json(&corpo).unwrap();
    assert_eq!(v.get("zonas").unwrap().lista().unwrap().len(), 3);
    assert_eq!(v.get("analise").unwrap().get("lux_alvo").unwrap().num(), Some(220.0));
}

#[test]
fn api_post_projeto_completo_e_erro() {
    let texto = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/projeto.json")).unwrap();
    let (status, _, corpo) = web::tratar("POST", "/api/projetar", &texto);
    assert_eq!(status, 200);
    let v = nucleo::parse_json(&corpo).unwrap();
    assert_eq!(v.get("cenas").unwrap().lista().unwrap().len(), 4);
    let (status, _, corpo) = web::tratar("POST", "/api/projetar", "{quebrado");
    assert_eq!(status, 400);
    assert!(corpo.contains("erro"));
    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
