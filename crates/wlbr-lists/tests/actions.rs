use std::fs;
use std::path::{Path, PathBuf};

use regex::{Regex, RegexBuilder};
use wlbr_lists::term_lines::parse_terms;

const NAMES_THAT_ONLY_SHOW: [&str; 33] = [
    "backup",
    "baixar",
    "buscar",
    "callback",
    "consultar",
    "detalhe",
    "detalhes",
    "export",
    "exportar",
    "gerenciar",
    "imprimir",
    "lista",
    "listagem",
    "listar",
    "mostrar",
    "nova",
    "novo",
    "pesquisar",
    "process",
    "store",
    "valida",
    "valida-login",
    "validar",
    "validar-login",
    "validate",
    "ver",
    "verifica",
    "verifica-login",
    "verificar",
    "verificar-email",
    "verify",
    "verify-email",
    "visualizar",
];

const VERBS_WITH_AN_OBJECT: [(&str, &str); 30] = [
    ("abrir", "caixa"),
    ("ativa", "usuario"),
    ("autorizar", "pagamento"),
    ("baixar", "titulo"),
    ("charge", "card"),
    ("close", "order"),
    ("cria", "conta"),
    ("devolver", "pedido"),
    ("drop", "database"),
    ("efetuar", "pagamento"),
    ("excluir", "cliente"),
    ("flush", "cache"),
    ("gera", "boleto"),
    ("habilita", "usuario"),
    ("importa", "dados"),
    ("modificar", "cadastro"),
    ("mudar", "status"),
    ("process", "payment"),
    ("reativar", "cliente"),
    ("rename", "file"),
    ("renovar", "contrato"),
    ("restaurar", "backup"),
    ("restore", "backup"),
    ("run", "migration"),
    ("set", "status"),
    ("stop", "server"),
    ("submit", "order"),
    ("sync", "database"),
    ("transfer", "fund"),
    ("unlock", "user"),
];

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(repository().join(path)).unwrap()
}

fn actions() -> Vec<Regex> {
    read("lists/actions.grep")
        .lines()
        .map(|line| {
            RegexBuilder::new(line)
                .case_insensitive(true)
                .build()
                .unwrap()
        })
        .collect()
}

fn leaves(actions: &[Regex], name: &str) -> bool {
    actions.iter().any(|action| action.is_match(name))
}

#[test]
fn grep_and_the_tests_read_the_same_expressions() {
    let file = read("lists/actions.grep");
    assert!(file.ends_with('\n') && !file.contains('\r'));
    for line in file.lines() {
        assert!(!line.trim().is_empty() && !line.starts_with('#'), "{line}");
        assert!(!line.contains("(?") && !line.contains("[["), "{line}");
        let escaped = line.split('\\').skip(1).all(|rest| rest.starts_with('.'));
        assert!(escaped, "{line}");
    }
}

#[test]
fn a_name_that_changes_something_leaves_the_list() {
    let actions = actions();
    for name in parse_terms(&read("vocabulary/sectors/01-actions.txt")) {
        let only_shows = NAMES_THAT_ONLY_SHOW.contains(&name.as_str());
        assert_eq!(leaves(&actions, &name), !only_shows, "{name}");
    }
    for name in [
        "excluir-cliente",
        "clientes/12/excluir",
        "pedido_excluir.php",
        "excluirCliente",
        "excluiCliente",
        "btnExcluir",
        "delPedido",
        "apagaCliente",
        "api/deleteUser",
        "dropTable",
        "limpa_cache.php",
        "clearSession",
        "zerar-estoque",
        "cancelar-pedido",
        "cancelaPedido.php",
        "cancelOrder",
        "estornar",
        "estorna-pagamento",
        "refundPayment",
        "sign-out",
        "signout",
        "logout_all",
        "logoutall",
        "logoutSso",
        "forceLogout",
        "sairDoSistema",
        "exit.php",
        "encerrarSessao",
        "encerra-sessao",
        "connect/endsession",
        "session/end",
        "gerar-boleto",
        "gerarboleto",
        "gera_boleto.php",
        "emitir-nota-fiscal",
        "emitecontracheque.php",
        "nfe/inutilizar",
        "enviar_email",
        "enviarEmail",
        "enviaremail",
        "enviaNotaFiscal",
        "sendMail.php",
        "resend_confirmation",
        "finalizar-compra",
        "finaliza_pedido.php",
        "comprar",
        "baixa-titulo",
        "aprova-pedido",
        "confirmOrder",
        "desativar-usuario",
        "desativa-usuario",
        "ativa_conta.php",
        "disableUser",
        "reset-password",
        "alteraSenha",
        "updateStatus",
        "salvar_produto.php",
        "saveUser",
        "addUser.php",
        "insertUser",
        "createDataset",
        "abrirchamado",
        "fecharpedido",
        "actuator/shutdown",
        "actuator/restart",
        "safeRestart",
        "quietDown",
        "server/stop",
        "cache/flush",
        "migration.php",
        "pedidos/12/mover",
        "users/impersonate",
        "silk/cleardb",
        "front/cron.php",
        "crontab.php",
        "cronjob.php",
        "wp-cron.php",
        "runJob",
        "installer.php",
        "deploy.php",
    ] {
        assert!(leaves(&actions, name), "{name}");
    }
}

#[test]
fn an_action_leaves_in_every_spelling() {
    let actions = actions();
    for (verb, object) in VERBS_WITH_AN_OBJECT {
        let (initial, rest) = object.split_at(1);
        let capitalized = format!("{}{rest}", initial.to_uppercase());
        for name in [
            format!("{verb}-{object}"),
            format!("{verb}_{object}"),
            format!("{verb}{object}"),
            format!("{verb}{capitalized}"),
            format!("{verb}_{object}.php"),
            format!("financeiro/{verb}{capitalized}"),
        ] {
            assert!(leaves(&actions, &name), "{name}");
        }
    }
}

#[test]
fn a_name_that_only_looks_like_an_action_stays() {
    let actions = actions();
    for name in [
        ".env.save",
        "wp-config.php.save",
        "INSTALL.txt",
        "UPGRADE.txt",
        "backup.zip",
        "dump.sql",
        "banco",
        "address",
        "edital",
        "installments",
        "contas-a-pagar",
        "contasapagar",
        "transferencias",
        "cadastro",
        "cadastrados",
        "agendamentos",
        "processos",
        "publico",
        "publica",
        "geral",
        "criancas",
        "exclusivo",
        "presets",
        "salvador",
        "gravacoes",
        "alteracoes",
        "alterdata",
        "zenvia",
        "sendgrid",
        "enviados",
        "login",
        "checkout",
        "created_at",
        "updated_at",
        "refreshToken",
        "realms/master/protocol/openid-connect/token",
        "petpg/abrirConsultaPeticoes.do",
        "admin/reports/updates",
        "CHANGELOG.txt",
        "Makefile",
        "composer.lock",
        "logs/sendmail.log",
        "wp-content/plugins/all-in-one-wp-migration/storage",
        "dispatch.fcgi",
        "change-password",
        "trocar-senha",
        "incompleteOrders",
        "alternativa_plano",
        ".git/info/exclude",
    ] {
        assert!(!leaves(&actions, name), "{name}");
    }
    for name in parse_terms(&read("lists/content/directories-first-pass.txt")) {
        assert!(!leaves(&actions, &name), "{name}");
    }
}

#[test]
fn no_example_sends_parameters_from_a_list_with_actions() {
    let guides = ["docs/guide/using-the-lists.md", "docs/guide/target-list.md"];
    for page in guides.into_iter().chain(["README.md"]) {
        let text = read(page);
        let with_parameters = || text.lines().filter(|line| line.contains("?FUZZ="));
        assert!(
            with_parameters().count() > 0 || !guides.contains(&page),
            "{page}"
        );
        for line in with_parameters() {
            assert!(line.contains("sem-acoes"), "{page}: {line}");
        }
    }
}
