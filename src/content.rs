//! Section text in English, Spanish and Catalan.
//!
//! The texts are the owner's (18 Dec 2026). They live here until the Markdown
//! loader reads `assets/content/<lang>/`; [`SectionText`] stays the shape the
//! UI uses either way.
//!
//! TODO(owner): the CV PDF download link goes in once the PDF is hosted.

use bevy::prelude::*;

use crate::sections::Section;

/// The language the UI and the section text are shown in.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    #[default]
    En,
    Es,
    Ca,
}

/// All languages, in switcher order.
pub const LANGUAGES: [Language; 3] = [Language::En, Language::Es, Language::Ca];

impl Language {
    /// Short tag, as used for `assets/content/<lang>/` and `<html lang>`.
    #[expect(
        dead_code,
        reason = "the Markdown content loader will key files by language code"
    )]
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Es => "es",
            Language::Ca => "ca",
        }
    }

    /// Label on the language switcher.
    pub fn label(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::Es => "ES",
            Language::Ca => "CA",
        }
    }

    /// The next language in switcher order, wrapping around.
    pub fn next(self) -> Self {
        match self {
            Language::En => Language::Es,
            Language::Es => Language::Ca,
            Language::Ca => Language::En,
        }
    }
}

/// One section's title and body in one language.
pub struct SectionText {
    pub title: &'static str,
    pub body: &'static str,
}

/// The welcome screen's title and intro line.
pub struct WelcomeText {
    pub title: &'static str,
    pub intro: &'static str,
}

/// Welcome text in a language.
pub fn welcome_text(language: Language) -> WelcomeText {
    match language {
        Language::En => WelcomeText {
            title: en::WELCOME_TITLE,
            intro: en::WELCOME_INTRO,
        },
        Language::Es => WelcomeText {
            title: es::WELCOME_TITLE,
            intro: es::WELCOME_INTRO,
        },
        Language::Ca => WelcomeText {
            title: ca::WELCOME_TITLE,
            intro: ca::WELCOME_INTRO,
        },
    }
}

/// Text of a section in a language.
pub fn section_text(section: Section, language: Language) -> SectionText {
    match language {
        Language::En => en::section(section),
        Language::Es => es::section(section),
        Language::Ca => ca::section(section),
    }
}

mod en {
    use crate::sections::Section;

    use super::SectionText;

    pub const WELCOME_TITLE: &str = "After Hour Fishing";
    pub const WELCOME_INTRO: &str = "Nicolás Merayo Martos. I study data, build games and ship products. Fish up a section, or pick one directly.";

    pub fn section(section: Section) -> SectionText {
        match section {
            Section::About => SectionText {
                title: "Who am I?",
                body: ABOUT,
            },
            Section::Cv => SectionText {
                title: "Curriculum Vitae",
                body: CV,
            },
            Section::Projects => SectionText {
                title: "Projects",
                body: PROJECTS,
            },
            Section::Contact => SectionText {
                title: "Contact",
                body: CONTACT,
            },
        }
    }

    const ABOUT: &str = r#"I study Computational Mathematics and Data Analytics at Universitat Autònoma de Barcelona, second year completed, expected to finish in June 2028. In September 2027 I go to the University of Groningen on Erasmus Plus, back in January 2028.

Outside class I build things. I co-built the ordering platform for Nori Shop, a real takeaway business in Sant Cugat, and I am developing Overclocked, a menu-based incremental RPG on Roblox. This portfolio is one of those things: a small product, built in Rust with Bevy, running in your browser.

I am interested in product management, data and games, ideally all three at once. I speak Spanish and Catalan natively and English with full professional competence."#;

    const CV: &str = r#"Product and game projects

Overclocked, personal game project, Roblox, 2026 to present. I wrote the game design document and defined the Phase 1 scope, planned the analytics funnel from first fight to first boss, and specified monetisation compliance before implementation.

Nori Shop ordering platform, co-developer, Mira-sol, Sant Cugat, 2026 to present. Ordering software for a real takeaway business, from staging to production readiness, across feature scope, security, legal pages, licensing and rider delivery.

Data projects

Drive failure alerts, cost-sensitive modelling. A cost model for failure alerts, alert threshold and budget derived from the cost ratio, risk ranking validated with Kaplan-Meier survival curves.

Statistical modelling of the Barcelona housing market. Non-parametric bootstrap goodness-of-fit test in R on 10,106 homes. Prices follow a mixture of neighbourhood-specific log-normal distributions.

Bimodal computer vision pipeline, shape and colour. k-NN classifier with cosine distance reaching 92.01% exact accuracy, pixel segmentation in RGB and HSV to cut manual catalogue audit time.

Experience

Waiter, dining room and bar, El Celler d'en Medir, June 2024 to April 2026. Part-time while studying, coordinating the dining room team, till and stock counts.

Education

Universitat Autònoma de Barcelona. Degree in Computational Mathematics and Data Analytics, expected June 2028. Erasmus Plus, University of Groningen, September 2027 to January 2028.

Skills

Product: competitor benchmarking, funnel and retention analysis, monetisation design, live-ops planning, scope definition.
Machine learning and statistics: k-NN, k-Means, PCA, bootstrap, permutation inference, linear programming, numerical methods, statistical inference, mathematical modelling.
Programming: Python, R, SQL. Tools: scikit-learn, NumPy, Pandas, OpenCV, ggplot2, Tidyverse, Git, GitHub.

Full CV as PDF: download. Availability: summers, or second semester as a curricular internship."#;

    const PROJECTS: &str = r#"Overclocked. A menu-based incremental and gear RPG on Roblox. Build a machine through the history of computing, fight with Heat and Overclock. I designed the systems, the analytics funnel and the monetisation rules, and coordinate parallel development teams.

Nori Shop. Ordering platform for a Japanese takeaway in Mira-sol, Sant Cugat, co-built with my brother. Web ordering, store panel, payments, rider delivery, legal and licensing, built for a real business with real customers.

Aprenentatge-Backblaze. When should you replace a hard drive before it fails? A cost model for failure alerts, balancing review cost against unannounced failure, validated with Kaplan-Meier survival curves. The model ranks risk well and overestimates absolute risk, which is exactly why calibration matters.
Report: niu1752648.github.io/aprenentatge-backblaze

Bootstrap-Idealista. Do Barcelona home prices follow one distribution? A non-parametric bootstrap test on 10,106 homes says no, it is a mixture of neighbourhood log-normals.
github.com/nicxoxo/Bootstrap-Idealista

Knn-Kmeans-Classifier. Garment recognition by shape and colour, k-NN and k-Means, 92.01% exact accuracy on shape.
github.com/nicxoxo/Knn-Kmeans-Classifier

After Hour Fishing. This site. Rust, Bevy, WebGL2, a fisherman, a sun with sunglasses, and a display font built for the occasion."#;

    const CONTACT: &str = r#"The fastest way to reach me is email: nicolas.merayo@autonoma.cat
LinkedIn: linkedin.com/in/nicxo
GitHub: github.com/nicxoxo and github.com/NIU1752648
Based in Sabadell, Barcelona. Open to internships in product, data and games, summers or second semester as a curricular internship."#;
}

mod es {
    use crate::sections::Section;

    use super::SectionText;

    pub const WELCOME_TITLE: &str = "After Hour Fishing";
    pub const WELCOME_INTRO: &str = "Nicolás Merayo Martos. Estudio datos, construyo juegos y lanzo productos. Pesca una sección, o elige una directamente.";

    pub fn section(section: Section) -> SectionText {
        match section {
            Section::About => SectionText {
                title: "¿Quién soy?",
                body: ABOUT,
            },
            Section::Cv => SectionText {
                title: "Currículum",
                body: CV,
            },
            Section::Projects => SectionText {
                title: "Proyectos",
                body: PROJECTS,
            },
            Section::Contact => SectionText {
                title: "Contacto",
                body: CONTACT,
            },
        }
    }

    const ABOUT: &str = r#"Estudio Matemáticas Computacionales y Analítica de Datos en la Universitat Autònoma de Barcelona, segundo curso completado, con finalización prevista en junio de 2028. En septiembre de 2027 voy a la Universidad de Groninga con Erasmus Plus, de vuelta en enero de 2028.

Fuera de clase construyo cosas. Co-creé la plataforma de pedidos de Nori Shop, un negocio real de comida para llevar en Sant Cugat, y estoy desarrollando Overclocked, un RPG incremental basado en menús en Roblox. Este portfolio es una de esas cosas: un producto pequeño, hecho en Rust con Bevy, funcionando en tu navegador.

Me interesan la gestión de producto, los datos y los videojuegos, idealmente las tres cosas a la vez. Hablo español y catalán nativos e inglés con competencia profesional completa."#;

    const CV: &str = r#"Proyectos de producto y juego

Overclocked, proyecto personal de juego, Roblox, 2026 a actualidad. Escribí el documento de diseño y definí el alcance de la Fase 1, planifiqué el embudo de analítica desde el primer combate hasta el primer jefe, y especifiqué el cumplimiento de monetización antes de la implementación.

Plataforma de pedidos de Nori Shop, co-desarrollador, Mira-sol, Sant Cugat, 2026 a actualidad. Software de pedidos para un negocio real, desde staging hasta la preparación para producción, en alcance de funcionalidades, seguridad, páginas legales, licencias y reparto con riders.

Proyectos de datos

Alertas de fallo de discos, modelización sensible al coste. Modelo de coste para alertas de fallo, umbral y presupuesto derivados de la ratio de costes, ordenación por riesgo validada con curvas de supervivencia de Kaplan-Meier.

Modelización estadística del mercado inmobiliario de Barcelona. Test de bondad de ajuste bootstrap no paramétrico en R sobre 10.106 viviendas. Los precios siguen una mezcla de distribuciones log-normales por barrio.

Pipeline bimodal de visión por computador, forma y color. Clasificador k-NN con distancia coseno, 92,01% de precisión exacta, segmentación de píxeles en RGB y HSV para reducir la auditoría manual del catálogo.

Experiencia

Camarero, sala y barra, El Celler d'en Medir, junio de 2024 a abril de 2026. A tiempo parcial mientras estudiaba, coordinando el equipo de sala, caja y recuentos de stock.

Educación

Universitat Autònoma de Barcelona. Grado en Matemáticas Computacionales y Analítica de Datos, previsto junio de 2028. Erasmus Plus, Universidad de Groninga, septiembre de 2027 a enero de 2028.

Habilidades

Producto: análisis de la competencia, análisis de embudos y retención, diseño de monetización, planificación de live-ops, definición de alcance.
Machine learning y estadística: k-NN, k-Means, PCA, bootstrap, inferencia por permutaciones, programación lineal, métodos numéricos, inferencia estadística, modelización matemática.
Programación: Python, R, SQL. Herramientas: scikit-learn, NumPy, Pandas, OpenCV, ggplot2, Tidyverse, Git, GitHub.

CV completo en PDF: descargar. Disponibilidad: veranos, o segundo semestre como prácticas curriculares."#;

    const PROJECTS: &str = r#"Overclocked. RPG incremental y de equipo basado en menús en Roblox. Construye una máquina a través de la historia de la computación, lucha con Heat y Overclock. Diseñé los sistemas, el embudo de analítica y las reglas de monetización, y coordino equipos de desarrollo en paralelo.

Nori Shop. Plataforma de pedidos para un takeaway japonés en Mira-sol, Sant Cugat, co-creada con mi hermano. Pedidos web, panel de tienda, pagos, reparto con riders, legal y licencias, para un negocio real con clientes reales.

Aprenentatge-Backblaze. ¿Cuándo hay que sustituir un disco duro antes de que falle? Modelo de coste para alertas de fallo, equilibrando coste de revisión y fallo no anunciado, validado con curvas de Kaplan-Meier. El modelo ordena bien el riesgo y sobreestima el riesgo absoluto, por eso importa la calibración.
Informe: niu1752648.github.io/aprenentatge-backblaze

Bootstrap-Idealista. ¿Siguen los precios de la vivienda en Barcelona una sola distribución? Un test bootstrap no paramétrico sobre 10.106 viviendas dice que no, es una mezcla de log-normales por barrio.
github.com/nicxoxo/Bootstrap-Idealista

Knn-Kmeans-Classifier. Reconocimiento de prendas por forma y color, k-NN y k-Means, 92,01% de precisión exacta en forma.
github.com/nicxoxo/Knn-Kmeans-Classifier

After Hour Fishing. Esta web. Rust, Bevy, WebGL2, un pescador, un sol con gafas de sol, y una tipografía display hecha para la ocasión."#;

    const CONTACT: &str = r#"La forma más rápida de contactarme es el correo: nicolas.merayo@autonoma.cat
LinkedIn: linkedin.com/in/nicxo
GitHub: github.com/nicxoxo y github.com/NIU1752648
En Sabadell, Barcelona. Abierto a prácticas en producto, datos y videojuegos, veranos o segundo semestre como prácticas curriculares."#;
}

mod ca {
    use crate::sections::Section;

    use super::SectionText;

    pub const WELCOME_TITLE: &str = "After Hour Fishing";
    pub const WELCOME_INTRO: &str = "Nicolás Merayo Martos. Estudio dades, construeixo jocs i llenço productes. Pesca una secció, o tria'n una directament.";

    pub fn section(section: Section) -> SectionText {
        match section {
            Section::About => SectionText {
                title: "Qui sóc?",
                body: ABOUT,
            },
            Section::Cv => SectionText {
                title: "Currículum",
                body: CV,
            },
            Section::Projects => SectionText {
                title: "Projectes",
                body: PROJECTS,
            },
            Section::Contact => SectionText {
                title: "Contacte",
                body: CONTACT,
            },
        }
    }

    const ABOUT: &str = r#"Estudio Matemàtiques Computacionals i Analítica de Dades a la Universitat Autònoma de Barcelona, segon curs completat, amb finalització prevista el juny de 2028. El setembre de 2027 vaig a la Universitat de Groningen amb Erasmus Plus, de tornada el gener de 2028.

Fora de classe construeixo coses. Vaig co-crear la plataforma de comandes de Nori Shop, un negoci real de menjar per emportar a Sant Cugat, i estic desenvolupant Overclocked, un RPG incremental basat en menús a Roblox. Aquest portfolio és una d'aquestes coses: un producte petit, fet en Rust amb Bevy, funcionant al teu navegador.

M'interessen la gestió de producte, les dades i els videojocs, idealment les tres coses alhora. Parlo castellà i català natius i anglès amb competència professional completa."#;

    const CV: &str = r#"Projectes de producte i joc

Overclocked, projecte personal de joc, Roblox, 2026 a actualitat. Vaig escriure el document de disseny i vaig definir l'abast de la Fase 1, vaig planificar l'embut d'analítica des del primer combat fins al primer cap, i vaig especificar el compliment de monetització abans de la implementació.

Plataforma de comandes de Nori Shop, co-desenvolupador, Mira-sol, Sant Cugat, 2026 a actualitat. Programari de comandes per a un negoci real, des d'staging fins a la preparació per a producció, en abast de funcionalitats, seguretat, pàgines legals, llicències i repartiment amb riders.

Projectes de dades

Alertes de fallada de discos, modelització sensible al cost. Model de cost per a alertes de fallada, llindar i pressupost derivats de la ràtio de costos, ordenació per risc validada amb corbes de supervivència de Kaplan-Meier.

Modelització estadística del mercat immobiliari de Barcelona. Test de bondat d'ajust bootstrap no paramètric en R sobre 10.106 habitatges. Els preus segueixen una barreja de distribucions log-normals per barri.

Pipeline bimodal de visió per computador, forma i color. Classificador k-NN amb distància cosinus, 92,01% de precisió exacta, segmentació de píxels en RGB i HSV per reduir l'auditoria manual del catàleg.

Experiència

Cambrer, sala i barra, El Celler d'en Medir, juny de 2024 a abril de 2026. A temps parcial mentre estudiava, coordinant l'equip de sala, caixa i recomptes d'estoc.

Educació

Universitat Autònoma de Barcelona. Grau en Matemàtiques Computacionals i Analítica de Dades, previst juny de 2028. Erasmus Plus, Universitat de Groningen, setembre de 2027 a gener de 2028.

Habilitats

Producte: anàlisi de la competència, anàlisi d'embuts i retenció, disseny de monetització, planificació de live-ops, definició d'abast.
Machine learning i estadística: k-NN, k-Means, PCA, bootstrap, inferència per permutacions, programació lineal, mètodes numèrics, inferència estadística, modelització matemàtica.
Programació: Python, R, SQL. Eines: scikit-learn, NumPy, Pandas, OpenCV, ggplot2, Tidyverse, Git, GitHub.

CV complet en PDF: descarregar. Disponibilitat: estius, o segon semestre com a pràctiques curriculars."#;

    const PROJECTS: &str = r#"Overclocked. RPG incremental i d'equip basat en menús a Roblox. Construeix una màquina a través de la història de la computació, lluita amb Heat i Overclock. Vaig dissenyar els sistemes, l'embut d'analítica i les regles de monetització, i coordino equips de desenvolupament en paral·lel.

Nori Shop. Plataforma de comandes per a un takeaway japonès a Mira-sol, Sant Cugat, co-creada amb el meu germà. Comandes web, panell de botiga, pagaments, repartiment amb riders, legal i llicències, per a un negoci real amb clients reals.

Aprenentatge-Backblaze. Quan cal substituir un disc dur abans que falli? Model de cost per a alertes de fallada, equilibrant cost de revisió i fallada no anunciada, validat amb corbes de Kaplan-Meier. El model ordena bé el risc i sobreestima el risc absolut, per això importa el calibratge.
Informe: niu1752648.github.io/aprenentatge-backblaze

Bootstrap-Idealista. Segueixen els preus de l'habitatge a Barcelona una sola distribució? Un test bootstrap no paramètric sobre 10.106 habitatges diu que no, és una barreja de log-normals per barri.
github.com/nicxoxo/Bootstrap-Idealista

Knn-Kmeans-Classifier. Reconeixement de peces de roba per forma i color, k-NN i k-Means, 92,01% de precisió exacta en forma.
github.com/nicxoxo/Knn-Kmeans-Classifier

After Hour Fishing. Aquesta web. Rust, Bevy, WebGL2, un pescador, un sol amb ulleres de sol, i una tipografia display feta per a l'ocasió."#;

    const CONTACT: &str = r#"La manera més ràpida de contactar-me és el correu: nicolas.merayo@autonoma.cat
LinkedIn: linkedin.com/in/nicxo
GitHub: github.com/nicxoxo i github.com/NIU1752648
A Sabadell, Barcelona. Obert a pràctiques en producte, dades i videojocs, estius o segon semestre com a pràctiques curriculars."#;
}
