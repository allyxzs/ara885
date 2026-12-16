//! Elevação da fachada em SVG, gerada pelo próprio código: grade de
//! janelas, zonas mapeadas, feixe do projetor no chão e, no gráfico da
//! demo, a linha do tempo do storyboard. Determinístico byte a byte.

use crate::nucleo::{demo, Projeto};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Fachada desenhada (sem linha do tempo) — saída de `projetar --svg`.
pub fn fachada_svg(p: &Projeto) -> String {
    desenhar(p, false)
}

/// Gráfico da demo: fachada + storyboard + números do projetor.
pub fn grafico_svg() -> String {
    desenhar(&demo(), true)
}

fn desenhar(p: &Projeto, com_storyboard: bool) -> String {
    let a = p.analisar().expect("projeto válido");
    let f = &p.fachada;
    let (largura, altura) = (880, if com_storyboard { 620 } else { 540 });
    // prédio: caixa máxima 420x360, escala uniforme, base em y=440
    let escala = (420.0 / f.largura_m).min(360.0 / f.altura_m);
    let (pw, ph) = (f.largura_m * escala, f.altura_m * escala);
    let (x0, base) = ((largura as f64 - pw) / 2.0, 440.0);
    let topo = base - ph;
    let sx = |x_m: f64| x0 + x_m * escala;
    let sy = |y_m: f64| base - y_m * escala; // y em metros a partir do chão
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\">\n"));
    svg.push_str(&format!("<rect width=\"{largura}\" height=\"{altura}\" fill=\"#0b1626\"/>\n"));
    // estrelas fixas (padrão determinístico)
    for i in 0..46 {
        let ex = (i * 173 + 41) % 860 + 10;
        let ey = (i * 67 + 23) % 150 + 12;
        svg.push_str(&format!("<circle cx=\"{ex}\" cy=\"{ey}\" r=\"1.4\" fill=\"#cfe0f4\" opacity=\"0.7\"/>\n"));
    }
    svg.push_str("<circle cx=\"798\" cy=\"58\" r=\"22\" fill=\"#e9e2c8\"/>\n");
    svg.push_str("<circle cx=\"788\" cy=\"50\" r=\"19\" fill=\"#0b1626\"/>\n");
    svg.push_str(&format!(
        "<text x=\"40\" y=\"42\" font-family=\"monospace\" font-size=\"20\" fill=\"#f2e3c2\">ARA 885 · Projeção Mapeada — {}</text>\n",
        esc(&p.nome)));
    svg.push_str(&format!(
        "<text x=\"40\" y=\"66\" font-family=\"monospace\" font-size=\"13\" fill=\"#93a7c4\">fachada {:.0}x{:.0} m · {} andares · {} colunas · canvas {}x{} px · ambiente {}</text>\n",
        f.largura_m, f.altura_m, f.andares, f.colunas, f.canvas_px().0, f.canvas_px().1, p.ambiente));
    // prédios vizinhos em silhueta
    svg.push_str("<rect x=\"70\" y=\"210\" width=\"120\" height=\"230\" fill=\"#101e33\"/>\n");
    svg.push_str("<rect x=\"700\" y=\"160\" width=\"110\" height=\"280\" fill=\"#101e33\"/>\n");
    for i in 0..18 {
        let (vx, vy) = (86 + (i % 3) * 36, 232 + (i / 3) * 34);
        let cor = if i % 4 == 0 { "#c98f3d" } else { "#1c2f4d" };
        svg.push_str(&format!("<rect x=\"{vx}\" y=\"{vy}\" width=\"16\" height=\"20\" fill=\"{cor}\"/>\n"));
        let (vx2, vy2) = (716 + (i % 3) * 32, 186 + (i / 3) * 40);
        let cor2 = if i % 5 == 0 { "#c98f3d" } else { "#1c2f4d" };
        svg.push_str(&format!("<rect x=\"{vx2}\" y=\"{vy2}\" width=\"15\" height=\"22\" fill=\"{cor2}\"/>\n"));
    }
    // feixe do projetor (atrás da fachada, sobre o céu)
    let (proj_x, proj_y) = (largura as f64 / 2.0, 502.0);
    svg.push_str(&format!(
        "<polygon points=\"{proj_x:.0},{proj_y:.0} {x0:.0},{topo:.0} {:.0},{topo:.0} {:.0},{base:.0} {x0:.0},{base:.0}\" fill=\"#f6d488\" opacity=\"0.16\"/>\n",
        x0 + pw, x0 + pw));
    // corpo do prédio e janelas
    svg.push_str(&format!(
        "<rect x=\"{x0:.1}\" y=\"{topo:.1}\" width=\"{pw:.1}\" height=\"{ph:.1}\" fill=\"#2a3348\" stroke=\"#48597a\" stroke-width=\"2\"/>\n"));
    for j in f.janelas() {
        let acesa = (j.andar * 7 + j.coluna * 3) % 5 < 2;
        let cor = if acesa { "#e8b34b" } else { "#16233a" };
        svg.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{cor}\" stroke=\"#0b1626\"/>\n",
            sx(j.x), sy(j.y + j.altura), j.largura * escala, j.altura * escala));
    }
    // zonas mapeadas por cima
    for z in &p.zonas {
        svg.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" opacity=\"0.5\" stroke=\"{}\" stroke-width=\"2\" stroke-dasharray=\"6 3\"/>\n",
            sx(z.x), sy(z.topo()), z.largura * escala, z.altura * escala, z.cor, z.cor));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#ffffff\">{}</text>\n",
            sx(z.x) + 5.0, sy(z.topo()) + 16.0, esc(&z.nome)));
    }
    // calçada e projetor no chão
    svg.push_str(&format!("<rect x=\"0\" y=\"{base:.0}\" width=\"{largura}\" height=\"{}\" fill=\"#1a2436\"/>\n", altura as f64 - base));
    svg.push_str(&format!("<line x1=\"0\" y1=\"{base:.0}\" x2=\"{largura}\" y2=\"{base:.0}\" stroke=\"#48597a\" stroke-width=\"2\"/>\n"));
    for i in 0..11 {
        let lx = i * 88;
        svg.push_str(&format!("<line x1=\"{lx}\" y1=\"{base:.0}\" x2=\"{}\" y2=\"{altura}\" stroke=\"#121c2e\" stroke-width=\"3\"/>\n", lx - 30));
    }
    svg.push_str(&format!(
        "<rect x=\"{:.0}\" y=\"{:.0}\" width=\"64\" height=\"34\" rx=\"6\" fill=\"#11161f\" stroke=\"#93a7c4\" stroke-width=\"2\"/>\n",
        proj_x - 32.0, proj_y - 14.0));
    svg.push_str(&format!(
        "<circle cx=\"{proj_x:.0}\" cy=\"{:.0}\" r=\"11\" fill=\"#f6d488\" stroke=\"#11161f\" stroke-width=\"3\"/>\n",
        proj_y + 3.0));
    svg.push_str(&format!(
        "<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"12\" fill=\"#93a7c4\">projetor {:.0} lm · {:.0} m · throw {:.2}</text>\n",
        proj_x + 44.0, proj_y + 8.0, p.projetor.lumens, p.projetor.distancia_m, p.projetor.throw_ratio));
    svg.push_str(&format!(
        "<text x=\"40\" y=\"470\" font-family=\"monospace\" font-size=\"13\" fill=\"#f2e3c2\">área projetada {:.0} m² ({:.0}% da fachada) · {:.0} lux (alvo {:.0}) · brilho {} · precisa {:.0} lm</text>\n",
        a.area_projetada_m2, a.cobertura_pct, a.lux_resultante, a.lux_alvo,
        a.veredito_brilho, a.lumens_necessarios));
    if com_storyboard {
        // linha do tempo do storyboard
        let (tx0, tx1, ty) = (40.0f64, 840.0f64, 536.0f64);
        svg.push_str("<text x=\"40\" y=\"528\" font-family=\"monospace\" font-size=\"13\" fill=\"#93a7c4\">storyboard</text>\n");
        let inicios = p.inicios();
        let cores = ["#e8b34b", "#2e9e8f", "#e2703a", "#7fb2e5", "#c95d8f", "#9ecb6e"];
        for (i, c) in p.cenas.iter().enumerate() {
            let bx = tx0 + inicios[i] / a.duracao_total_s * (tx1 - tx0);
            let bw = c.duracao_s / a.duracao_total_s * (tx1 - tx0);
            svg.push_str(&format!(
                "<rect x=\"{bx:.1}\" y=\"{ty:.0}\" width=\"{:.1}\" height=\"30\" fill=\"{}\" opacity=\"0.85\" stroke=\"#0b1626\"/>\n",
                (bw - 3.0).max(4.0), cores[i % cores.len()]));
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"11\" fill=\"#0b1626\">{}</text>\n",
                bx + 6.0, ty + 13.0, esc(&c.nome)));
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.0}\" font-family=\"monospace\" font-size=\"11\" fill=\"#0b1626\">{:.0}s · {} · {}%</text>\n",
                bx + 6.0, ty + 26.0, c.duracao_s, c.transicao, c.intensidade_pct));
        }
        svg.push_str(&format!(
            "<text x=\"40\" y=\"592\" font-family=\"monospace\" font-size=\"13\" fill=\"#93a7c4\">{} cenas · {:.0} s no total · distância ideal {:.1} m (desvio {:+.0}%) · subida {:.1}°</text>\n",
            p.cenas.len(), a.duracao_total_s, a.distancia_ideal_m, a.desvio_distancia_pct, a.angulo_subida_deg));
    }
    svg.push_str("</svg>\n");
    svg
}
