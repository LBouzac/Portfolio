//! Fabrique `site/index.html`. Les textes sont dans `contenu.rs`, la mise en page ici.

mod contenu;

use contenu::*;
use maud::{DOCTYPE, Html, html};

const SITE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/site");
const ICONE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='8' fill='%230d1117'/%3E%3Cpath d='M10 6v20M10 21c0-6 12-3 12-10' fill='none' stroke='%233fb950' stroke-width='3'/%3E%3Cg fill='%23e6edf3'%3E%3Ccircle cx='10' cy='7' r='3.5'/%3E%3Ccircle cx='10' cy='25' r='3.5'/%3E%3Ccircle cx='22' cy='10' r='3.5'/%3E%3C/g%3E%3C/svg%3E";

fn main() -> std::io::Result<()> {
    std::fs::write(format!("{SITE}/index.html"), page().into_string())?;
    println!("Page écrite dans {SITE}/index.html");
    Ok(())
}

/// Dans les textes, `~` est une espace insécable.
fn t(texte: &str) -> String {
    texte.replace('~', "\u{a0}")
}

fn page() -> Html {
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (TITRE) }
                meta name="description" content=(DESCRIPTION);
                meta name="theme-color" content="#0d1117";
                meta property="og:type" content="website";
                meta property="og:locale" content="fr_FR";
                meta property="og:url" content=(ADRESSE);
                meta property="og:title" content=(TITRE);
                meta property="og:description" content=(DESCRIPTION);
                meta property="og:image" content={ (ADRESSE) "images/partage.png" };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content=(TITRE);
                meta name="twitter:card" content="summary_large_image";
                link rel="icon" href=(ICONE);
                link rel="preload" href="polices/inter.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href="style.css";
            }
            body {
                main {
                    (accueil())
                    ul.branches { @for p in &PROJETS { (branche(p)) } }
                    div.tronc {
                        (section("Mon parcours", "git log --graph", parcours()))
                        (section("Ce que j’utilise", "git branch -a", competences()))
                        @for p in &PROJETS { (projet(p)) }
                        (section("Ce qui revient d’un projet à l’autre", "git diff --stat", reperes()))
                        (contact())
                    }
                }
                footer {
                    p { (t(COLOPHON)) " " a href=(DEPOT) { "Voir le code de cette page" } "." }
                }
            }
        }
    }
}

fn accueil() -> Html {
    html! {
        header.accueil {
            (reseau())
            p.metier { (METIER) }
            h1 { (NOM) }
            p.accroche { (t(ACCROCHE)) }
            p.situation { (t(SITUATION)) br; (t(RECHERCHE.0)) " " strong { (t(RECHERCHE.1)) } "." }
            (liens(true))
            // `m2` et `tout` (style.css) masquent des blocs selon la durée cochée
            fieldset.temps {
                legend { (t("Vous avez combien de temps~?")) }
                @for (id, duree) in [("t30", "30~s"), ("t2", "2~min~30"), ("t4", "4~min")] {
                    label { input type="radio" name="temps" id=(id) checked[id == "t4"]; (t(duree)) }
                }
            }
        }
    }
}

/// Les trois branches qui descendent du haut de l’écran jusqu’aux cartes des projets.
fn reseau() -> Html {
    let grand = [
        (
            "bleu",
            "M1040-900V150a30 30 0 0 1-30 30H90a30 30 0 0 0-30 30V340",
        ),
        (
            "violet",
            "M1072-900V182a30 30 0 0 1-30 30H498a30 30 0 0 0-30 30V340",
        ),
        (
            "jaune",
            "M1104-900V214a30 30 0 0 1-30 30H906a30 30 0 0 0-30 30V340",
        ),
    ];
    let petit = [
        ("bleu", "M400 20H50a20 20 0 0 0-20 20V120"),
        ("violet", "M400 38H68a20 20 0 0 0-20 20V120"),
        ("jaune", "M400 56H86a20 20 0 0 0-20 20V120"),
    ];
    html! {
        svg.reseau.large viewBox="0 60 1200 240" aria-hidden="true" {
            @for (c, d) in grand { path class=(c) d=(d) pathLength="1" {} }
            g.commits {
                circle cx="1040" cy="60" r="11" {} circle cx="1072" cy="-60" r="11" {} circle cx="1104" cy="110" r="11" {}
                circle cx="300" cy="180" r="11" {} circle cx="760" cy="212" r="11" {} circle cx="990" cy="244" r="11" {}
            }
        }
        svg.reseau.etroit viewBox="0 0 350 100" aria-hidden="true" {
            @for (c, d) in petit { path class=(c) d=(d) pathLength="1" {} }
            g.commits { circle cx="250" cy="20" r="7" {} circle cx="180" cy="38" r="7" {} circle cx="300" cy="56" r="7" {} }
        }
    }
}

fn liens(avec_adresse: bool) -> Html {
    html! {
        ul.liens {
            @if avec_adresse { li { (adresse()) } }
            @for (nom, url) in LIENS { li { a href=(url) { (nom) } } }
        }
    }
}

fn adresse() -> Html {
    html! { a href={ "mailto:" (EMAIL) } { (EMAIL) } }
}

fn titre(texte: &str) -> Html {
    html! { h2.titre { (t(texte)) } }
}

fn section(nom: &str, commande: &str, corps: Html) -> Html {
    html! {
        section.m2 {
            div.entete { (titre(nom)) code aria-hidden="true" { "$ " (commande) } }
            (corps)
        }
    }
}

fn image(i: &Image, differee: bool) -> Html {
    html! {
        img src={ "images/" (i.fichier) } width=(i.largeur) height=(i.hauteur)
            loading=[differee.then_some("lazy")] fetchpriority=[i.prioritaire.then_some("high")] alt=(i.alt);
    }
}

fn ecran(i: &Image, differee: bool) -> Html {
    html! { div.ecran { (image(i, differee)) } }
}

fn icone(p: &Projet) -> Html {
    html! { svg.icone viewBox="0 0 64 64" aria-hidden="true" { (Html::from_already_escaped_const(p.icone)) } }
}

fn branche(p: &Projet) -> Html {
    html! {
        li class=(p.couleur) {
            (icone(p))
            div.nom { h2 { (t(p.nom)) } span.etat { (p.etat) } }
            p.suite { "La main " (p.suite) }
            p { (p.resume) }
            div.actions {
                a.bouton href=(p.lien.1) { (t(p.lien.0)) }
                a.detail.m2 href={ "#" (p.ancre) } { (t(p.nom)) " en détail" }
            }
            div.vitrine { @for i in p.ecrans { (ecran(i, false)) } }
        }
    }
}

fn projet(p: &Projet) -> Html {
    let [debut @ .., fin] = p.texte;
    html! {
        section id=(p.ancre) class={ "projet m2 " (p.couleur) } {
            (titre(p.titre))
            div.texte {
                @for x in debut { p { (t(x)) } }
                p.tout { (t(fin)) }
            }
            @match &p.detail {
                Detail::Telephones(images) => div.trois { @for i in images { (ecran(i, true)) } },
                Detail::Rapport { large, etroit, legende } => figure {
                    div.ecran {
                        picture {
                            source media="(max-width: 599px)" srcset={ "images/" (etroit.fichier) } width=(etroit.largeur) height=(etroit.hauteur);
                            (image(large, true))
                        }
                    }
                    figcaption { (legende) }
                },
                Detail::Jeux(jeux) => ul.jeux {
                    @for (nom, fichier) in jeux {
                        li { (image(&Image::new(fichier, 480, 300, ""), true)) (nom) }
                    }
                },
            }
            dl.plaque.tout { (definitions(&p.plaque)) }
        }
    }
}

fn definitions(lignes: &[(&str, &str)]) -> Html {
    html! { @for (terme, valeur) in lignes { div { dt { (terme) } dd { (t(valeur)) } } } }
}

/// Listes du plus ancien au plus récent : la dernière étape est celle en cours.
fn etape(nom: &str, en_cours: bool) -> Html {
    html! { h3 { (nom) @if en_cours { " " span.encours { "en cours" } } } }
}

fn parcours() -> Html {
    html! {
        ol.formation {
            @for (i, (dates, diplome, ecole)) in FORMATION.iter().enumerate() {
                li { (etape(diplome, i + 1 == FORMATION.len())) p { (dates) } p { (ecole) } }
            }
        }
        ol.postes {
            @for (i, p) in POSTES.iter().enumerate() {
                li { (etape(p.entreprise, i + 1 == POSTES.len())) p { (p.role) } p { (t(p.dates)) } p.detail { (p.texte) } }
            }
        }
        p.langues { (LANGUES.0) " : " (LANGUES.1) }
    }
}

fn competences() -> Html {
    html! {
        p.legende { span.quotidien { "tous les jours chez Proges" } span.apprends { "j’apprends" } }
        div.competences {
            @for (domaine, couleur, noms) in COMPETENCES {
                h3 class=(couleur) { (domaine) }
                ul class=(couleur) {
                    @for nom in noms {
                        @let niveau = match nom.chars().last() { Some('*') => "quotidien", Some('?') => "apprends", _ => "" };
                        li class=(niveau) { (nom.trim_end_matches(['*', '?'])) }
                    }
                }
            }
        }
    }
}

fn reperes() -> Html {
    html! { div.reperes { @for (nom, texte) in REPERES { div { h3 { (nom) } p { (t(texte)) } } } } }
}

/// Les trois branches rejoignent le tronc.
fn fusion() -> Html {
    html! {
        svg.fusion viewBox="0 0 420 260" aria-hidden="true" {
            path d="M430 40H300a40 40 0 0 0-40 40v10a40 40 0 0 1-40 40H60" {}
            path d="M430 130H60" {}
            path d="M430 220H300a40 40 0 0 1-40-40v-10a40 40 0 0 0-40-40" {}
            circle cx="340" cy="40" r="13" {} circle cx="340" cy="130" r="13" {} circle cx="340" cy="220" r="13" {}
            circle.tete cx="60" cy="130" r="26" {}
        }
    }
}

fn contact() -> Html {
    html! {
        section.contact {
            (fusion())
            p.pousser aria-hidden="true" { "$ git push origin la-suite" }
            (titre("Me joindre"))
            p.m2 { (DISPONIBILITE) }
            p.adresse { (adresse()) }
            (liens(false))
            p { (LIEU) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichiers_cites_presents() {
        let page = page().into_string();
        let cites: Vec<_> = page
            .split('"')
            .map(|v| v.strip_prefix(ADRESSE).unwrap_or(v))
            .filter(|v| v.starts_with("images/") || v.starts_with("polices/") || *v == "style.css")
            .collect();
        assert!(cites.len() > 10);
        for f in cites {
            assert!(
                std::path::Path::new(SITE).join(f).is_file(),
                "fichier absent : {f}"
            );
        }
    }

    #[test]
    fn insecables_remplacees_partout() {
        assert!(!page().into_string().contains('~'));
    }
}
