//! Núcleo do ARA 885 Projeção Mapeada: fachada com grade de janelas,
//! mapeamento de conteúdo por superfície/zona, storyboard de cenas e
//! estimativas de brilho (lúmens/lux) e de distância/throw do projetor.
//! Só std, sem crates. Coordenadas em metros, origem no canto inferior
//! esquerdo da fachada (y cresce para cima, como no prédio de verdade).

/// Refletância típica de parede clara fosca.
pub const REFLETANCIA: f64 = 0.75;
/// Fator de utilização: perdas de lente, alinhamento e máscara.
pub const UTILIZACAO: f64 = 0.70;
/// Densidade padrão do canvas de conteúdo, em pixels por metro.
pub const PX_POR_METRO: f64 = 32.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Fachada {
    pub largura_m: f64,
    pub altura_m: f64,
    pub andares: u32,
    pub colunas: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Janela {
    pub andar: u32,   // 1 = térreo
    pub coluna: u32,  // 1 = esquerda
    pub x: f64,       // canto inferior esquerdo, metros
    pub y: f64,
    pub largura: f64,
    pub altura: f64,
}

impl Fachada {
    pub fn validar(&self) -> Result<(), String> {
        if !(4.0..=200.0).contains(&self.largura_m) {
            return Err("largura da fachada fora da faixa 4–200 m".into());
        }
        if !(3.0..=200.0).contains(&self.altura_m) {
            return Err("altura da fachada fora da faixa 3–200 m".into());
        }
        if self.andares == 0 || self.andares > 80 {
            return Err("andares fora da faixa 1–80".into());
        }
        if self.colunas == 0 || self.colunas > 60 {
            return Err("colunas fora da faixa 1–60".into());
        }
        Ok(())
    }
    pub fn area_total(&self) -> f64 {
        self.largura_m * self.altura_m
    }
    /// Janela padrão: 45% do vão horizontal, 50% do pé-direito, centrada.
    pub fn janelas(&self) -> Vec<Janela> {
        let vao = self.largura_m / self.colunas as f64;
        let pe = self.altura_m / self.andares as f64;
        let (jw, jh) = (vao * 0.45, pe * 0.50);
        let mut v = Vec::new();
        for andar in 1..=self.andares {
            for coluna in 1..=self.colunas {
                v.push(Janela {
                    andar,
                    coluna,
                    x: (coluna - 1) as f64 * vao + (vao - jw) / 2.0,
                    y: (andar - 1) as f64 * pe + (pe - jh) / 2.0,
                    largura: jw,
                    altura: jh,
                });
            }
        }
        v
    }
    pub fn area_vidro(&self) -> f64 {
        let js = self.janelas();
        js.len() as f64 * js.first().map(|j| j.largura * j.altura).unwrap_or(0.0)
    }
    pub fn area_parede(&self) -> f64 {
        self.area_total() - self.area_vidro()
    }
    pub fn cobertura_vidro_pct(&self) -> f64 {
        100.0 * self.area_vidro() / self.area_total()
    }
    /// Canvas de conteúdo recomendado, em pixels.
    pub fn canvas_px(&self) -> (u32, u32) {
        (
            (self.largura_m * PX_POR_METRO).round() as u32,
            (self.altura_m * PX_POR_METRO).round() as u32,
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Zona {
    pub nome: String,
    pub superficie: String, // parede | vidro | cornija | base | torre
    pub x: f64,
    pub y: f64, // base da zona, metros a partir do chão
    pub largura: f64,
    pub altura: f64,
    pub conteudo: String,
    pub cor: String, // #rrggbb
}

impl Zona {
    pub fn area(&self) -> f64 {
        self.largura * self.altura
    }
    pub fn topo(&self) -> f64 {
        self.y + self.altura
    }
    pub fn direita(&self) -> f64 {
        self.x + self.largura
    }
    pub fn px(&self) -> (u32, u32) {
        (
            (self.largura * PX_POR_METRO).round() as u32,
            (self.altura * PX_POR_METRO).round() as u32,
        )
    }
    pub fn dentro_da(&self, f: &Fachada) -> bool {
        self.x >= 0.0 && self.y >= 0.0 && self.direita() <= f.largura_m + 1e-9
            && self.topo() <= f.altura_m + 1e-9 && self.largura > 0.0 && self.altura > 0.0
    }
    /// Área de interseção com outra zona (0 se não se tocam).
    pub fn sobreposicao(&self, outra: &Zona) -> f64 {
        let dx = self.direita().min(outra.direita()) - self.x.max(outra.x);
        let dy = self.topo().min(outra.topo()) - self.y.max(outra.y);
        if dx > 0.0 && dy > 0.0 { dx * dy } else { 0.0 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cena {
    pub nome: String,
    pub duracao_s: f64,
    pub transicao: String, // corte | fade | desliza | pulso
    pub intensidade_pct: u32,
    pub zonas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Projetor {
    pub lumens: f64,
    pub distancia_m: f64,
    pub throw_ratio: f64, // distância / largura da imagem
    pub altura_m: f64,    // altura da lente sobre o chão
}

#[derive(Debug, Clone, PartialEq)]
pub struct Projeto {
    pub nome: String,
    pub fachada: Fachada,
    pub zonas: Vec<Zona>,
    pub cenas: Vec<Cena>,
    pub projetor: Projetor,
    pub ambiente: String, // noite | rua | entardecer
}

/// Lux alvo na superfície conforme a luz ambiente do entorno.
pub fn lux_alvo(ambiente: &str) -> Result<f64, String> {
    match ambiente {
        "noite" => Ok(120.0),
        "rua" => Ok(220.0),
        "entardecer" => Ok(450.0),
        outro => Err(format!("ambiente desconhecido: {outro} (use noite, rua ou entardecer)")),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub area_projetada_m2: f64,
    pub cobertura_pct: f64,
    pub lux_alvo: f64,
    pub lumens_necessarios: f64,
    pub lux_resultante: f64,
    pub veredito_brilho: &'static str,
    pub largura_imagem_m: f64,
    pub throw_necessario: f64,
    pub distancia_ideal_m: f64,
    pub desvio_distancia_pct: f64,
    pub angulo_subida_deg: f64,
    pub duracao_total_s: f64,
    pub avisos: Vec<String>,
}

/// Lúmens para atingir `lux` sobre `area` m² de parede clara.
pub fn lumens_para(area_m2: f64, lux: f64) -> f64 {
    lux * area_m2 / (REFLETANCIA * UTILIZACAO)
}

/// Lux resultante de `lumens` espalhados sobre `area` m².
pub fn lux_de(lumens: f64, area_m2: f64) -> f64 {
    if area_m2 <= 0.0 { 0.0 } else { lumens * REFLETANCIA * UTILIZACAO / area_m2 }
}

pub fn veredito(lux: f64, alvo: f64) -> &'static str {
    if lux >= alvo {
        "forte"
    } else if lux >= 0.7 * alvo {
        "adequado"
    } else if lux >= 0.4 * alvo {
        "fraco"
    } else {
        "insuficiente"
    }
}

/// Distância em que a lente de throw `tr` preenche `largura` metros.
pub fn distancia_ideal(tr: f64, largura_imagem_m: f64) -> f64 {
    tr * largura_imagem_m
}

impl Projeto {
    pub fn validar(&self) -> Result<(), String> {
        self.fachada.validar()?;
        lux_alvo(&self.ambiente)?;
        if self.zonas.is_empty() {
            return Err("projeto sem zonas de mapeamento".into());
        }
        if self.cenas.is_empty() {
            return Err("storyboard sem cenas".into());
        }
        for z in &self.zonas {
            if !z.dentro_da(&self.fachada) {
                return Err(format!("zona '{}' fora da fachada ou com tamanho inválido", z.nome));
            }
            if !matches!(z.superficie.as_str(), "parede" | "vidro" | "cornija" | "base" | "torre") {
                return Err(format!("superfície desconhecida na zona '{}': {}", z.nome, z.superficie));
            }
        }
        for c in &self.cenas {
            if c.duracao_s <= 0.0 || c.duracao_s > 3600.0 {
                return Err(format!("duração inválida na cena '{}'", c.nome));
            }
            if c.intensidade_pct > 100 {
                return Err(format!("intensidade acima de 100% na cena '{}'", c.nome));
            }
            if !matches!(c.transicao.as_str(), "corte" | "fade" | "desliza" | "pulso") {
                return Err(format!("transição desconhecida na cena '{}': {}", c.nome, c.transicao));
            }
            for nome in &c.zonas {
                if !self.zonas.iter().any(|z| &z.nome == nome) {
                    return Err(format!("cena '{}' cita zona inexistente '{}'", c.nome, nome));
                }
            }
        }
        let p = &self.projetor;
        if p.lumens <= 0.0 || p.distancia_m <= 0.0 || p.throw_ratio <= 0.0 || p.altura_m < 0.0 {
            return Err("parâmetros do projetor inválidos".into());
        }
        Ok(())
    }

    /// Início de cada cena na linha do tempo, em segundos.
    pub fn inicios(&self) -> Vec<f64> {
        let mut t = 0.0;
        self.cenas.iter().map(|c| { let i = t; t += c.duracao_s; i }).collect()
    }

    pub fn analisar(&self) -> Result<Analise, String> {
        self.validar()?;
        let alvo = lux_alvo(&self.ambiente)?;
        let area: f64 = self.zonas.iter().map(|z| z.area()).sum();
        let lux = lux_de(self.projetor.lumens, area);
        let largura_imagem = self.zonas.iter().map(|z| z.direita()).fold(0.0, f64::max)
            - self.zonas.iter().map(|z| z.x).fold(f64::INFINITY, f64::min);
        let ideal = distancia_ideal(self.projetor.throw_ratio, largura_imagem);
        let mut avisos = Vec::new();
        for i in 0..self.zonas.len() {
            for j in (i + 1)..self.zonas.len() {
                let s = self.zonas[i].sobreposicao(&self.zonas[j]);
                if s > 0.01 {
                    avisos.push(format!(
                        "zonas '{}' e '{}' se sobrepõem em {:.1} m² (brilho dobrado na interseção)",
                        self.zonas[i].nome, self.zonas[j].nome, s));
                }
            }
            if self.zonas[i].superficie == "vidro" {
                avisos.push(format!(
                    "zona '{}' cai sobre vidro: parte da luz atravessa e o conteúdo vaza para dentro",
                    self.zonas[i].nome));
            }
        }
        if lux < 0.7 * alvo {
            avisos.push(format!(
                "brilho {}: {:.0} lux contra alvo de {:.0} — considere projetor de {:.0} lúmens ou reduzir a área",
                veredito(lux, alvo), lux, alvo, lumens_para(area, alvo)));
        }
        let desvio = 100.0 * (self.projetor.distancia_m - ideal) / ideal;
        if desvio.abs() > 15.0 {
            avisos.push(format!(
                "distância {:.1} m desvia {:+.0}% da ideal {:.1} m para esta lente (throw {:.2})",
                self.projetor.distancia_m, desvio, ideal, self.projetor.throw_ratio));
        }
        let angulo = ((self.fachada.altura_m / 2.0 - self.projetor.altura_m)
            / self.projetor.distancia_m).atan().to_degrees();
        if angulo > 25.0 {
            avisos.push(format!(
                "ângulo de subida de {:.1}° pede correção keystone forte ou andaime para o projetor",
                angulo));
        }
        Ok(Analise {
            area_projetada_m2: area,
            cobertura_pct: 100.0 * area / self.fachada.area_total(),
            lux_alvo: alvo,
            lumens_necessarios: lumens_para(area, alvo),
            lux_resultante: lux,
            veredito_brilho: veredito(lux, alvo),
            largura_imagem_m: largura_imagem,
            throw_necessario: self.projetor.distancia_m / largura_imagem,
            distancia_ideal_m: ideal,
            desvio_distancia_pct: desvio,
            angulo_subida_deg: angulo,
            duracao_total_s: self.cenas.iter().map(|c| c.duracao_s).sum(),
            avisos,
        })
    }
}

/// Projeto padrão proporcional, usado pela página web a partir de
/// parâmetros simples (largura, altura, andares, colunas, projetor).
pub fn projeto_padrao(fachada: Fachada, projetor: Projetor, ambiente: &str) -> Projeto {
    let (l, a) = (fachada.largura_m, fachada.altura_m);
    Projeto {
        nome: "Fachada sob medida".into(),
        zonas: vec![
            Zona { nome: "cornija".into(), superficie: "cornija".into(),
                   x: 0.0, y: a * 0.92, largura: l, altura: a * 0.08,
                   conteudo: "faixa de luz que acende a borda do prédio".into(), cor: "#e8b34b".into() },
            Zona { nome: "painel".into(), superficie: "parede".into(),
                   x: l * 0.25, y: a * 0.33, largura: l * 0.50, altura: a * 0.50,
                   conteudo: "conteúdo principal: animação e tipografia".into(), cor: "#2e9e8f".into() },
            Zona { nome: "letreiro".into(), superficie: "base".into(),
                   x: l * 0.15, y: a * 0.04, largura: l * 0.70, altura: a * 0.08,
                   conteudo: "assinatura do evento na base".into(), cor: "#e2703a".into() },
        ],
        cenas: vec![
            Cena { nome: "Abertura".into(), duracao_s: 8.0, transicao: "fade".into(),
                   intensidade_pct: 70, zonas: vec!["cornija".into()] },
            Cena { nome: "Despertar".into(), duracao_s: 12.0, transicao: "desliza".into(),
                   intensidade_pct: 100, zonas: vec!["cornija".into(), "painel".into()] },
            Cena { nome: "Assinatura".into(), duracao_s: 6.0, transicao: "pulso".into(),
                   intensidade_pct: 90,
                   zonas: vec!["painel".into(), "letreiro".into()] },
        ],
        fachada,
        projetor,
        ambiente: ambiente.into(),
    }
}

/// Demo determinística: prédio fictício, data de referência 2026-12-16.
pub fn demo() -> Projeto {
    Projeto {
        nome: "Ed. Aurora (fictício) — Noite das Janelas".into(),
        fachada: Fachada { largura_m: 20.0, altura_m: 24.0, andares: 8, colunas: 6 },
        zonas: vec![
            Zona { nome: "cornija".into(), superficie: "cornija".into(),
                   x: 0.0, y: 22.0, largura: 20.0, altura: 2.0,
                   conteudo: "coroa de luz âmbar desenhando a borda".into(), cor: "#e8b34b".into() },
            Zona { nome: "painel".into(), superficie: "parede".into(),
                   x: 5.0, y: 8.0, largura: 10.0, altura: 8.0,
                   conteudo: "maré tipográfica: palavras que sobem pelos andares".into(), cor: "#2e9e8f".into() },
            Zona { nome: "letreiro".into(), superficie: "base".into(),
                   x: 3.0, y: 1.0, largura: 14.0, altura: 2.0,
                   conteudo: "assinatura NOITE DAS JANELAS sobre a portaria".into(), cor: "#e2703a".into() },
        ],
        cenas: vec![
            Cena { nome: "Abertura".into(), duracao_s: 8.0, transicao: "fade".into(),
                   intensidade_pct: 70, zonas: vec!["cornija".into()] },
            Cena { nome: "Maré de palavras".into(), duracao_s: 16.0, transicao: "desliza".into(),
                   intensidade_pct: 100, zonas: vec!["cornija".into(), "painel".into()] },
            Cena { nome: "Janelas acendem".into(), duracao_s: 12.0, transicao: "pulso".into(),
                   intensidade_pct: 85, zonas: vec!["painel".into()] },
            Cena { nome: "Assinatura".into(), duracao_s: 6.0, transicao: "corte".into(),
                   intensidade_pct: 100,
                   zonas: vec!["cornija".into(), "painel".into(), "letreiro".into()] },
        ],
        projetor: Projetor { lumens: 32000.0, distancia_m: 32.0, throw_ratio: 1.6, altura_m: 1.2 },
        ambiente: "noite".into(),
    }
}

// ---------- JSON mínimo (só std): leitura do exemplo e da API ----------

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Num(f64),
    Txt(String),
    Lista(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Obj(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn num(&self) -> Option<f64> {
        match self { Json::Num(n) => Some(*n), _ => None }
    }
    pub fn txt(&self) -> Option<&str> {
        match self { Json::Txt(s) => Some(s), _ => None }
    }
    pub fn lista(&self) -> Option<&[Json]> {
        match self { Json::Lista(v) => Some(v), _ => None }
    }
}

pub fn parse_json(s: &str) -> Result<Json, String> {
    let bytes: Vec<char> = s.chars().collect();
    let mut pos = 0usize;
    let v = valor(&bytes, &mut pos)?;
    pular(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err("JSON com lixo depois do valor".into());
    }
    Ok(v)
}

fn pular(b: &[char], p: &mut usize) {
    while *p < b.len() && b[*p].is_whitespace() { *p += 1; }
}

fn valor(b: &[char], p: &mut usize) -> Result<Json, String> {
    pular(b, p);
    match b.get(*p) {
        Some('{') => {
            *p += 1;
            let mut pares = Vec::new();
            pular(b, p);
            if b.get(*p) == Some(&'}') { *p += 1; return Ok(Json::Obj(pares)); }
            loop {
                let chave = match valor(b, p)? {
                    Json::Txt(s) => s,
                    _ => return Err("chave de objeto não é texto".into()),
                };
                pular(b, p);
                if b.get(*p) != Some(&':') { return Err("esperava ':' em objeto".into()); }
                *p += 1;
                pares.push((chave, valor(b, p)?));
                pular(b, p);
                match b.get(*p) {
                    Some(',') => *p += 1,
                    Some('}') => { *p += 1; return Ok(Json::Obj(pares)); }
                    _ => return Err("esperava ',' ou '}' em objeto".into()),
                }
            }
        }
        Some('[') => {
            *p += 1;
            let mut itens = Vec::new();
            pular(b, p);
            if b.get(*p) == Some(&']') { *p += 1; return Ok(Json::Lista(itens)); }
            loop {
                itens.push(valor(b, p)?);
                pular(b, p);
                match b.get(*p) {
                    Some(',') => *p += 1,
                    Some(']') => { *p += 1; return Ok(Json::Lista(itens)); }
                    _ => return Err("esperava ',' ou ']' em lista".into()),
                }
            }
        }
        Some('"') => {
            *p += 1;
            let mut s = String::new();
            loop {
                match b.get(*p) {
                    None => return Err("texto não fechado".into()),
                    Some('"') => { *p += 1; return Ok(Json::Txt(s)); }
                    Some('\\') => {
                        *p += 1;
                        match b.get(*p) {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('r') => s.push('\r'),
                            Some('u') => {
                                let hex: String = b.iter().skip(*p + 1).take(4).collect();
                                let n = u32::from_str_radix(&hex, 16)
                                    .map_err(|_| "escape \\u inválido")?;
                                s.push(char::from_u32(n).unwrap_or('?'));
                                *p += 4;
                            }
                            Some(c) => s.push(*c),
                            None => return Err("escape incompleto".into()),
                        }
                        *p += 1;
                    }
                    Some(c) => { s.push(*c); *p += 1; }
                }
            }
        }
        Some(c) if c.is_ascii_digit() || *c == '-' => {
            let ini = *p;
            while *p < b.len() && (b[*p].is_ascii_digit() || ".-+eE".contains(b[*p])) { *p += 1; }
            let txt: String = b[ini..*p].iter().collect();
            txt.parse::<f64>().map(Json::Num).map_err(|_| format!("número inválido: {txt}"))
        }
        _ => {
            for (palavra, v) in [("true", Json::Bool(true)), ("false", Json::Bool(false)),
                                 ("null", Json::Nulo)] {
                if b[*p..].starts_with(&palavra.chars().collect::<Vec<_>>()[..]) {
                    *p += palavra.len();
                    return Ok(v);
                }
            }
            Err("valor JSON inesperado".into())
        }
    }
}

fn campo_num(o: &Json, chave: &str) -> Result<f64, String> {
    o.get(chave).and_then(|v| v.num()).ok_or_else(|| format!("campo numérico ausente: {chave}"))
}
fn campo_txt(o: &Json, chave: &str) -> Result<String, String> {
    o.get(chave).and_then(|v| v.txt()).map(|s| s.to_string())
        .ok_or_else(|| format!("campo de texto ausente: {chave}"))
}

/// Lê um projeto completo do JSON (formato de exemplo/projeto.json).
pub fn projeto_de_json(texto: &str) -> Result<Projeto, String> {
    let raiz = parse_json(texto)?;
    let f = raiz.get("fachada").ok_or("campo ausente: fachada")?;
    let fachada = Fachada {
        largura_m: campo_num(f, "largura_m")?,
        altura_m: campo_num(f, "altura_m")?,
        andares: campo_num(f, "andares")? as u32,
        colunas: campo_num(f, "colunas")? as u32,
    };
    let mut zonas = Vec::new();
    for z in raiz.get("zonas").and_then(|v| v.lista()).ok_or("campo ausente: zonas")? {
        zonas.push(Zona {
            nome: campo_txt(z, "nome")?,
            superficie: campo_txt(z, "superficie")?,
            x: campo_num(z, "x")?,
            y: campo_num(z, "y")?,
            largura: campo_num(z, "largura")?,
            altura: campo_num(z, "altura")?,
            conteudo: z.get("conteudo").and_then(|v| v.txt()).unwrap_or("").into(),
            cor: z.get("cor").and_then(|v| v.txt()).unwrap_or("#e8b34b").into(),
        });
    }
    let mut cenas = Vec::new();
    for c in raiz.get("cenas").and_then(|v| v.lista()).ok_or("campo ausente: cenas")? {
        let zonas_cena = c.get("zonas").and_then(|v| v.lista())
            .ok_or("cena sem lista de zonas")?
            .iter().filter_map(|v| v.txt().map(|s| s.to_string())).collect();
        cenas.push(Cena {
            nome: campo_txt(c, "nome")?,
            duracao_s: campo_num(c, "duracao_s")?,
            transicao: campo_txt(c, "transicao")?,
            intensidade_pct: campo_num(c, "intensidade_pct")? as u32,
            zonas: zonas_cena,
        });
    }
    let pr = raiz.get("projetor").ok_or("campo ausente: projetor")?;
    let projeto = Projeto {
        nome: raiz.get("nome").and_then(|v| v.txt()).unwrap_or("Projeto sem nome").into(),
        fachada,
        zonas,
        cenas,
        projetor: Projetor {
            lumens: campo_num(pr, "lumens")?,
            distancia_m: campo_num(pr, "distancia_m")?,
            throw_ratio: campo_num(pr, "throw_ratio")?,
            altura_m: pr.get("altura_m").and_then(|v| v.num()).unwrap_or(1.2),
        },
        ambiente: raiz.get("ambiente").and_then(|v| v.txt()).unwrap_or("noite").into(),
    };
    projeto.validar()?;
    Ok(projeto)
}

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// Projeto + análise em JSON (API e `demo --json`).
pub fn projeto_json(p: &Projeto) -> String {
    let a = p.analisar().expect("projeto válido");
    let f = &p.fachada;
    let (cw, ch) = f.canvas_px();
    let janelas: Vec<String> = f.janelas().iter().map(|j| format!(
        "{{\"andar\":{},\"coluna\":{},\"x\":{:.2},\"y\":{:.2},\"largura\":{:.2},\"altura\":{:.2}}}",
        j.andar, j.coluna, j.x, j.y, j.largura, j.altura)).collect();
    let zonas: Vec<String> = p.zonas.iter().map(|z| {
        let (pw, ph) = z.px();
        format!("{{\"nome\":\"{}\",\"superficie\":\"{}\",\"x\":{:.2},\"y\":{:.2},\"largura\":{:.2},\"altura\":{:.2},\"area_m2\":{:.1},\"px\":[{},{}],\"conteudo\":\"{}\",\"cor\":\"{}\"}}",
            esc(&z.nome), esc(&z.superficie), z.x, z.y, z.largura, z.altura, z.area(), pw, ph,
            esc(&z.conteudo), esc(&z.cor))
    }).collect();
    let inicios = p.inicios();
    let cenas: Vec<String> = p.cenas.iter().zip(&inicios).map(|(c, ini)| format!(
        "{{\"nome\":\"{}\",\"inicio_s\":{:.1},\"duracao_s\":{:.1},\"transicao\":\"{}\",\"intensidade_pct\":{},\"zonas\":[{}]}}",
        esc(&c.nome), ini, c.duracao_s, esc(&c.transicao), c.intensidade_pct,
        c.zonas.iter().map(|z| format!("\"{}\"", esc(z))).collect::<Vec<_>>().join(","))).collect();
    let avisos: Vec<String> = a.avisos.iter().map(|v| format!("\"{}\"", esc(v))).collect();
    format!(
        "{{\"nome\":\"{}\",\"ambiente\":\"{}\",\"fachada\":{{\"largura_m\":{:.1},\"altura_m\":{:.1},\"andares\":{},\"colunas\":{},\"area_total_m2\":{:.1},\"area_vidro_m2\":{:.1},\"area_parede_m2\":{:.1},\"cobertura_vidro_pct\":{:.1},\"canvas_px\":[{},{}]}},\"janelas\":[{}],\"zonas\":[{}],\"cenas\":[{}],\"projetor\":{{\"lumens\":{:.0},\"distancia_m\":{:.1},\"throw_ratio\":{:.2},\"altura_m\":{:.1}}},\"analise\":{{\"area_projetada_m2\":{:.1},\"cobertura_pct\":{:.1},\"lux_alvo\":{:.0},\"lumens_necessarios\":{:.0},\"lux_resultante\":{:.1},\"veredito_brilho\":\"{}\",\"largura_imagem_m\":{:.1},\"throw_necessario\":{:.2},\"distancia_ideal_m\":{:.1},\"desvio_distancia_pct\":{:.1},\"angulo_subida_deg\":{:.1},\"duracao_total_s\":{:.1},\"avisos\":[{}]}}}}",
        esc(&p.nome), esc(&p.ambiente), f.largura_m, f.altura_m, f.andares, f.colunas,
        f.area_total(), f.area_vidro(), f.area_parede(), f.cobertura_vidro_pct(), cw, ch,
        janelas.join(","), zonas.join(","), cenas.join(","),
        p.projetor.lumens, p.projetor.distancia_m, p.projetor.throw_ratio, p.projetor.altura_m,
        a.area_projetada_m2, a.cobertura_pct, a.lux_alvo, a.lumens_necessarios,
        a.lux_resultante, a.veredito_brilho, a.largura_imagem_m, a.throw_necessario,
        a.distancia_ideal_m, a.desvio_distancia_pct, a.angulo_subida_deg, a.duracao_total_s,
        avisos.join(","))
}
