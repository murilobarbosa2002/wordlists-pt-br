//! Geração das listas finais a partir das fontes manuais e do ranking.

use std::collections::HashSet;

use crate::normalizar::dobrar_acentos;
use crate::ranquear::Linha;
use crate::url_termos::Tipo;

pub const TOP_1K: usize = 1_000;
pub const TOP_10K: usize = 10_000;

/// Variações de um termo manual: sem acento, hífen, sublinhado e junto, e plural simples.
#[must_use]
pub fn variacoes(termo: &str) -> Vec<String> {
    let base = termo.to_lowercase();
    let sem_acento = dobrar_acentos(&base);
    let mut v = vec![sem_acento.clone()];
    for sep in ['-', '_'] {
        if sem_acento.contains(sep) {
            v.push(sem_acento.replace(sep, "-"));
            v.push(sem_acento.replace(sep, "_"));
            v.push(sem_acento.replace(sep, ""));
        }
    }
    if !sem_acento.ends_with('s') && !sem_acento.contains(['.', '/']) {
        v.push(format!("{sem_acento}s"));
    }
    v
}

/// Monta a lista: termos manuais primeiro, depois os ranqueados, depois as variações dos manuais.
/// Sem duplicadas, sem linhas vazias, na ordem de relevância.
#[must_use]
pub fn montar(manuais: &[String], ranking: &[Linha], tipo: Tipo) -> Vec<String> {
    let mut vistos = HashSet::new();
    let mut saida = Vec::new();
    let mut adicionar = |t: String| {
        let t = t.trim().to_owned();
        if !t.is_empty() && vistos.insert(t.clone()) {
            saida.push(t);
        }
    };
    for m in manuais {
        adicionar(m.to_lowercase());
    }
    for l in ranking.iter().filter(|l| l.tipo == tipo) {
        adicionar(l.termo.clone());
    }
    for m in manuais {
        for v in variacoes(m) {
            adicionar(v);
        }
    }
    saida
}

/// Lê termos manuais: uma linha por termo, ignorando vazias e comentários (`#`).
#[must_use]
pub fn ler_termos(texto: &str) -> Vec<String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Conteúdo de um arquivo de lista: uma linha por termo, LF, com quebra de linha final.
#[must_use]
pub fn como_arquivo(termos: &[String]) -> String {
    if termos.is_empty() {
        return String::new();
    }
    let mut s = termos.join("\n");
    s.push('\n');
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha(t: &str, tipo: Tipo, d: usize) -> Linha {
        Linha {
            tipo,
            termo: t.into(),
            ocorrencias: 10,
            dominios: d,
        }
    }

    #[test]
    fn manuais_primeiro_depois_ranking_depois_variacoes() {
        let manuais = vec!["relatório".to_owned(), "nota-fiscal".to_owned()];
        let ranking = vec![
            linha("painel", Tipo::Caminho, 9),
            linha("pagina", Tipo::Parametro, 9),
        ];
        let lista = montar(&manuais, &ranking, Tipo::Caminho);
        assert_eq!(&lista[..3], ["relatório", "nota-fiscal", "painel"]);
        assert!(lista.contains(&"relatorio".to_owned()));
        assert!(lista.contains(&"nota_fiscal".to_owned()));
        assert!(lista.contains(&"notafiscal".to_owned()));
        assert!(
            !lista.contains(&"pagina".to_owned()),
            "parâmetro não entra na lista de caminhos"
        );
    }

    #[test]
    fn nao_repete_termos() {
        let manuais = vec!["painel".to_owned(), "Painel".to_owned()];
        let lista = montar(
            &manuais,
            &[linha("painel", Tipo::Caminho, 5)],
            Tipo::Caminho,
        );
        let mut unicas = lista.clone();
        unicas.sort();
        unicas.dedup();
        assert_eq!(lista.len(), unicas.len());
    }

    #[test]
    fn arquivo_vazio_quando_sem_termos() {
        assert_eq!(como_arquivo(&[]), "");
        assert_eq!(como_arquivo(&["a".into(), "b".into()]), "a\nb\n");
    }

    #[test]
    fn le_termos_ignorando_comentarios() {
        assert_eq!(ler_termos("# c\n\nboleto\n  pix \n"), ["boleto", "pix"]);
    }
}
