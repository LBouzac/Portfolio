//! Tous les textes de la page. `~` y est une espace insécable.

pub const NOM: &str = "Ludovic Bouzac";
pub const METIER: &str = "Développeur full-stack à Toulouse";
pub const TITRE: &str = "Ludovic Bouzac, développeur full-stack à Toulouse";
pub const DESCRIPTION: &str = "En alternance chez Proges, en C# et PostgreSQL. Trois projets : PVE Hub, LOSINT et Kermesse. Je cherche un CDI ou des missions à partir de 2027.";
pub const ACCROCHE: &str = "Je fais des logiciels qui rendent la~main à~ceux~qui s’en servent";
pub const SITUATION: &str = "Je développe en C# et PostgreSQL chez Proges, en alternance avec un Master Informatique à l’IPI Toulouse jusqu’en 2027.";
pub const RECHERCHE: (&str, &str) = ("Pour la suite, je cherche", "un~CDI~ou~des~missions");
pub const DISPONIBILITE: &str = "Pour un CDI ou des missions à partir de 2027.";
pub const LIEU: &str = "À Toulouse, permis B et véhicule.";
pub const EMAIL: &str = "bouzacludovic@gmail.com";
pub const LIENS: [(&str, &str); 2] = [
    ("LinkedIn", "https://www.linkedin.com/in/ludovic-bouzac/"),
    ("GitHub", "https://github.com/LBouzac"),
];
/// Adresse de la page en ligne, pour l’aperçu des partages.
pub const ADRESSE: &str = "https://lbouzac.github.io/Portfolio/";
pub const DEPOT: &str = "https://github.com/LBouzac/Portfolio";
pub const COLOPHON: &str = "Page fabriquée par un programme Rust, sans JavaScript, sans cookie et sans service extérieur. Les captures montrent des données de démonstration.";

pub struct Image {
    pub fichier: &'static str,
    pub largeur: u32,
    pub hauteur: u32,
    pub alt: &'static str,
    pub prioritaire: bool,
}

impl Image {
    pub const fn new(fichier: &'static str, largeur: u32, hauteur: u32, alt: &'static str) -> Self {
        Self {
            fichier,
            largeur,
            hauteur,
            alt,
            prioritaire: false,
        }
    }

    /// Chargée en premier : à réserver à la grande image du premier écran.
    const fn prioritaire(mut self) -> Self {
        self.prioritaire = true;
        self
    }
}

pub enum Detail {
    Telephones([Image; 3]),
    Rapport {
        large: Image,
        etroit: Image,
        legende: &'static str,
    },
    Jeux([(&'static str, &'static str); 6]),
}

pub struct Projet {
    /// Fin de la phrase d’accueil.
    pub suite: &'static str,
    pub nom: &'static str,
    /// Couleur de sa branche : une classe de style.css.
    pub couleur: &'static str,
    /// Ancre de sa partie détaillée.
    pub ancre: &'static str,
    /// Dessin SVG, dans un carré de 64.
    pub icone: &'static str,
    pub etat: &'static str,
    pub resume: &'static str,
    pub lien: (&'static str, &'static str),
    pub ecrans: &'static [Image],
    pub titre: &'static str,
    /// Le dernier paragraphe n’apparaît que dans la version de 4 min.
    pub texte: [&'static str; 3],
    pub detail: Detail,
    pub plaque: [(&'static str, &'static str); 6],
}

// shortcut: l’accueil est dessiné pour trois projets, revoir les colonnes de .branches (style.css) pour en ajouter un
pub static PROJETS: [Projet; 3] = [
    Projet {
        suite: "sur leur serveur",
        nom: "PVE~Hub",
        couleur: "bleu",
        ancre: "pve-hub",
        icone: r##"<rect x="11" y="12" width="42" height="12" rx="4"/><rect x="11" y="26" width="42" height="12" rx="4"/><rect x="11" y="40" width="42" height="12" rx="4"/><g fill="#3fb950"><circle cx="18" cy="18" r="3"/><circle cx="18" cy="32" r="3"/><circle cx="18" cy="46" r="3"/></g>"##,
        etat: "Code ouvert",
        resume: "Gérer un serveur Proxmox depuis son téléphone. L’assistant IA propose, la personne valide.",
        lien: (
            "Voir le code de PVE~Hub",
            "https://github.com/LBouzac/pvehub",
        ),
        ecrans: &[Image::new("pvehub-assistant.webp", 780, 1264, "Conversation avec l’assistant de PVE Hub : il signale qu’une machine n’a pas été sauvegardée depuis 12 jours et affiche un bouton Exécuter pour la sauvegarder.").prioritaire()],
        titre: "PVE~Hub, son serveur dans la poche",
        texte: ["Je fais tourner des serveurs Linux chez moi, sous Proxmox. PVE~Hub les pilote depuis un téléphone~: démarrer une machine, la sauvegarder, ou installer une application parmi environ 600.", "L’assistant intégré montre chaque commande avant de la lancer, avec la raison. Sans réponse au bout de 15~minutes, c’est refusé.", "Le chiffrement des notifications suit la RFC~8291. Un test compare le résultat à l’exemple officiel de la norme, au caractère près."],
        detail: Detail::Telephones([
            Image::new("pvehub-serveur.webp", 520, 1125, "État du serveur : 4 machines actives sur 5, processeur à 20 %, mémoire à 25 %."),
            Image::new("pvehub-store.webp", 520, 1125, "Le catalogue d’applications à installer, avec la mémoire et le disque demandés par chacune."),
            Image::new("pvehub-journal.webp", 520, 1125, "Le journal : une application hors ligne, une machine arrêtée, le rapport du matin."),
        ]),
        plaque: [
            ("Langages", "Python pour le serveur, JavaScript pour la page, Swift pour l’iPhone"),
            ("Dépendances", "Deux petits paquets Python, plus la bibliothèque d’Anthropic pour Claude"),
            ("Mémoire", "64~Mo alloués, une trentaine utilisée, dans un conteneur Alpine"),
            ("Assistants", "Neuf au choix, dont Claude, Mistral et Ollama en local"),
            ("Application iPhone", "En SwiftUI, compilée et envoyée sur TestFlight par GitHub Actions"),
            ("Installation", "Une commande à coller, puis des mises à jour en un geste. Licence MIT"),
        ],
    },
    Projet {
        suite: "sur leurs données",
        nom: "LOSINT",
        couleur: "violet",
        ancre: "losint",
        icone: r##"<circle cx="28" cy="28" r="14" fill="none" stroke="#e6edf3" stroke-width="6"/><path d="M39 39l12 12" stroke="#e6edf3" stroke-width="7" stroke-linecap="round"/><circle cx="28" cy="28" r="5" fill="#a371f7"/>"##,
        etat: "Code public",
        resume: "Retrouver ses informations personnelles exposées sur Internet, et suivre leur suppression.",
        lien: (
            "Voir le code de LOSINT",
            "https://github.com/LBouzac/LOSINT",
        ),
        ecrans: &[Image::new("losint-suivi.webp", 800, 1165, "Écran Suivi des suppressions de LOSINT : une page à relancer avec le lien de plainte de la CNIL, une autre à demander.")],
        titre: "LOSINT, retrouver ses traces et les faire effacer",
        texte: ["On entre son e-mail, son numéro, son nom et ses pseudos. LOSINT cherche où ils sont exposés et en tire une liste de choses à faire, la plus urgente en premier. L’outil est fait pour ses propres données.", "La demande de suppression RGPD est déjà rédigée. Au bout de 30~jours sans réponse, LOSINT propose de relancer et donne le lien de plainte de la CNIL.", "Il passe par les fuites connues, les comptes oubliés, les pages web et le registre des entreprises. Beaucoup de sites bloquent ces vérifications~: un compte n’est donc déclaré disparu que si le site a vraiment pu être revérifié."],
        detail: Detail::Rapport {
            large: Image::new("losint-rapport.webp", 1280, 706, "Extrait d’un rapport LOSINT, À faire en priorité : changer deux mots de passe (urgent), se méfier des appels, demander le retrait de deux pages (important), supprimer les comptes inutiles (quand tu peux)."),
            etroit: Image::new("losint-rapport-etroit.webp", 860, 886, ""),
            legende: "Extrait d’un rapport, avec des données fictives.",
        },
        plaque: [
            ("Langage", "Python asynchrone, avec trio et httpx"),
            ("Couverture", "Environ 3~700~sites par pseudo et 120 par e-mail"),
            ("Recherche web", "SearXNG, qui tourne en local dans Docker"),
            ("Rapports", "Gardés sur sa machine, et chacun comparé au précédent"),
            ("Scan mensuel", "Une notification seulement si quelque chose a changé"),
            ("Installation", "Une commande sur Proxmox, ou depuis PVE~Hub"),
        ],
    },
    Projet {
        suite: "sur la partie",
        nom: "Kermesse",
        couleur: "jaune",
        ancre: "kermesse",
        icone: r##"<path d="M10 28 32 10l22 18z" fill="#ff7b72"/><path d="M21 28 32 10l11 18z"/><rect x="14" y="28" width="36" height="24" rx="3" fill="#e3b341"/><circle cx="32" cy="40" r="7" fill="none" stroke="#0d1117" stroke-width="3"/><circle cx="32" cy="40" r="2"  fill="#0d1117"/>"##,
        etat: "En ligne",
        resume: "Une trentaine de jeux dans le navigateur. La télé affiche, les téléphones servent de manettes.",
        lien: ("Jouer sur kermesse.site", "https://kermesse.site"),
        ecrans: &[
            Image::new("kermesse-tele.webp", 1120, 630, "Kermesse sur la télé : six lutteurs de sumo dans une arène, avec les scores et un code pour rejoindre la partie."),
            Image::new("kermesse-manette.webp", 400, 866, "Le téléphone en manette : un joystick et un gros bouton Pousser."),
        ],
        titre: "Kermesse, une télé, des téléphones, une trentaine de jeux",
        texte: ["On donne un code à quatre chiffres et tout le monde joue depuis son navigateur. Il n’y a ni compte, ni cookie, ni publicité.", "Avec l’application Android, on joue même sans Internet~: un téléphone héberge la partie.", "Quand un téléphone se verrouille ou perd le réseau, le serveur garde sa place 20~secondes. La connexion se refait toute seule, et on retrouve son score et son tour. Dans beaucoup de jeux, des bots peuvent compléter la partie."],
        detail: Detail::Jeux([
            ("Lombrics", "kermesse-lombrics.webp"),
            ("Curling", "kermesse-curling.webp"),
            ("Échecs", "kermesse-echecs.webp"),
            ("Billard", "kermesse-billard.webp"),
            ("Motos", "kermesse-motos.webp"),
            ("Golf", "kermesse-golf.webp"),
        ]),
        plaque: [
            ("Temps réel", "WebSocket, avec reprise automatique après une coupure"),
            ("Interface", "JavaScript sans framework"),
            ("Échecs", "Contre l’ordinateur, six niveaux"),
            ("Olympiade", "20~épreuves, de la natation au bob"),
            ("En groupe", "Un seul code pour tous, et on enchaîne les jeux"),
            ("Vie privée", "Le pseudo est oublié après la partie, le chat n’est jamais enregistré"),
        ],
    },
];

pub struct Poste {
    pub entreprise: &'static str,
    pub role: &'static str,
    pub dates: &'static str,
    pub texte: &'static str,
}

/// Du plus ancien au plus récent.
pub const POSTES: [Poste; 2] = [
    Poste {
        entreprise: "Anras, DIME Saint-Jean",
        role: "Développeur en alternance, Plaisance-du-Touch",
        dates: "De juillet~2023 à juillet~2024",
        texte: "J’ai développé un site de suivi des variations d’horaire, de la base de données aux e-mails de notification, en PHP, SQL et JavaScript. J’allais aussi installer et dépanner des logiciels sur les différents sites.",
    },
    Poste {
        entreprise: "Proges, éditeur de logiciels",
        role: "Développeur en alternance, Labège",
        dates: "Depuis novembre~2024",
        texte: "Je conçois et développe des fenêtres pour la prochaine version du logiciel, en C# et PostgreSQL. J’ai aussi mis en place des tests unitaires, refait plusieurs parties du site de l’entreprise et développé un CRM interne pour suivre clients et devis.",
    },
];

/// Une branche de compétences ; `*` après un nom : tous les jours chez Proges, `?` : en cours d’apprentissage.
pub const COMPETENCES: [(&str, &str, &[&str]); 7] = [
    (
        "back-end",
        "vert",
        &["C#*", "Python", "Java", "PHP", "Rust?"],
    ),
    (
        "front-end",
        "bleu",
        &["JavaScript", "HTML et CSS", "TypeScript", "Angular"],
    ),
    ("mobile", "orange", &["Swift", "Kotlin"]),
    ("données", "jaune", &["PostgreSQL*", "MySQL"]),
    ("conception", "turquoise", &["UML", "Tests unitaires"]),
    (
        "infra",
        "violet",
        &["Linux", "Proxmox", "Docker", "Shell", "GitHub Actions"],
    ),
    ("ia", "rouge", &["Claude", "Claude Code", "Hermes Agent"]),
];

pub const REPERES: [(&str, &str); 4] = [
    (
        "La machine propose, la personne décide",
        "L’assistant intégré à PVE~Hub demande avant de lancer une commande, et LOSINT avant de suivre une nouvelle piste.",
    ),
    (
        "Pas d’alerte pour rien",
        "La notification mensuelle de LOSINT ne part que s’il y a du nouveau. Dans PVE~Hub, éteindre une machine soi-même ne déclenche rien.",
    ),
    (
        "Chez soi d’abord",
        "PVE~Hub et LOSINT s’installent sur son propre serveur. Kermesse n’appelle aucun service extérieur.",
    ),
    (
        "Prévoir la panne et la sortie",
        "Si la migration de PVE~Hub échoue, l’ancien conteneur redémarre tout seul. La notice va jusqu’à la désinstallation, clé SSH comprise.",
    ),
];

pub const FORMATION: [(&str, &str, &str); 4] = [
    (
        "2019 à 2022",
        "Bac pro Systèmes Numériques option RISC",
        "Lycée Jules Fil, Carcassonne",
    ),
    (
        "2022 à 2024",
        "BTS SIO option SLAM",
        "Institut Limayrac, Toulouse",
    ),
    ("2024 à 2025", "Bachelor CDAN", "IPI Toulouse"),
    ("2025 à 2027", "Master Informatique", "IPI Toulouse"),
];
pub const LANGUES: (&str, &str) = ("Langues", "Français natif, anglais B2, italien A1");
