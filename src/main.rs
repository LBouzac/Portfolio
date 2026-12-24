//! Fabrique `site/index.html`. Les textes sont dans `contenu.rs`, la mise en page ici.

mod contenu;

use contenu::*;
use maud::{DOCTYPE, Html, html};

const SITE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/site");
const ICONE: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='6' fill='%233d6076'/%3E%3Cpath d='M7 5v22M7 11h9v16M16 11h9v16' fill='none' stroke='%23fff' stroke-width='3'/%3E%3C/svg%3E";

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
                meta name="theme-color" content="#3d6076";
                link rel="icon" href=(ICONE);
                link rel="preload" href="polices/b612-700.woff2" as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href="style.css";
            }
            body {
                main {
                    (accueil())
                    ul.branches { @for p in &PROJETS { (branche(p)) } }
                    (section("En entreprise", postes()))
                    (section("Ce que j’utilise", outils()))
                    @for p in &PROJETS { (projet(p)) }
                    (section("Ce qui revient d’un projet à l’autre", reperes()))
                    (section("Formation", formation()))
                    (contact())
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
            p.nom { strong { (NOM) } " " span { (METIER) } }
            h1 { (t(ACCROCHE)) }
            div.situation {
                p { (t(SITUATION)) br; (t(RECHERCHE.0)) " " strong { (t(RECHERCHE.1)) } "." }
                (liens(true))
            }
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
    html! { h2.titre { span { (t(texte)) } } }
}

fn section(nom: &str, corps: Html) -> Html {
    html! { section.m2 { (titre(nom)) (corps) } }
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

fn branche(p: &Projet) -> Html {
    html! {
        li {
            p.suite { (p.suite) }
            h2 { (t(p.nom)) " " span.voyant { (p.etat) } }
            p { (p.resume) }
            p { a href=(p.lien.1) { (t(p.lien.0)) } }
            @match p.ecrans {
                [seul] => (ecran(seul, false)),
                plusieurs => div.duo { @for i in plusieurs { (ecran(i, false)) } },
            }
        }
    }
}

fn projet(p: &Projet) -> Html {
    let [debut @ .., fin] = p.texte;
    html! {
        section.projet.m2 {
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

fn postes() -> Html {
    html! {
        div.postes {
            @for p in POSTES {
                article {
                    h3 { (p.entreprise) }
                    p.doux { (p.role) br; (t(p.dates)) }
                    p { (p.texte) }
                }
            }
        }
    }
}

fn outils() -> Html {
    html! {
        div.outils {
            @for o in OUTILS {
                // --l : largeur du groupe, en colonnes sur 12
                div style={ "--l: " (o.largeur) } {
                    h3 { (o.titre) }
                    ul class=[o.couleur] { @for nom in o.noms { li.voyant { (nom) } } }
                }
            }
        }
    }
}

fn reperes() -> Html {
    html! { div.reperes { @for (nom, texte) in REPERES { div { h3 { (nom) } p { (t(texte)) } } } } }
}

fn formation() -> Html {
    html! {
        dl.formation {
            @for (dates, diplome, ecole) in FORMATION {
                div { dt { (dates) } dd { strong { (diplome) } ", " (ecole) } }
            }
            (definitions(&[LANGUES]))
        }
    }
}

fn contact() -> Html {
    html! {
        section.contact {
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
