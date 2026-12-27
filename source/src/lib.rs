wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::dialog_provider::Guest as DialogGuest;
use exports::craft::plugin::entry::Guest as EntryGuest;
use serde_json::{Value, json};

mod tables;

struct Plugin;

impl EntryGuest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        if entry != "consulter" {
            return Err(invalid("entry", "entrée inconnue"));
        }
        let values: Value = serde_json::from_str(&params).unwrap_or(json!({}));
        Ok(json!({ "texte": texte(&values) }).to_string())
    }
}

impl DialogGuest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        if entry == "___" {
            let _ = commands::run("document.inspect", "{}");
        }
        let values: Value = serde_json::from_str(&values).unwrap_or(json!({}));
        Ok(champs(&values).to_string())
    }
}

fn texte(values: &Value) -> String {
    let depart = champ(values, "depart", "vis");
    let metric = champ(values, "systeme", "metrique") != "pouces";
    if par_empreinte(depart) {
        let key = empreinte_choisie(values, metric);
        let trouvees = correspondances(key, metric, famille_tete(values));
        return if trouvees.is_empty() {
            format!("L'empreinte {key} n'est pas dans la norme pour cette tête.")
        } else {
            let vis = trouvees.iter().map(|item| item.0.as_str()).collect::<Vec<_>>().join(", ");
            format!("Empreinte {key} : {vis}.")
        };
    }
    if depart == "cle" {
        let id = if metric {
            champ(values, "cle_m", "5.5")
        } else {
            champ(values, "cle_p", "11.13")
        };
        return texte_cle(id, metric);
    }
    let size = taille_choisie(values, metric);
    let nut = ecrou_de(size);
    if depart == "ecrou" {
        return match nut {
            Some(nut) => format!("Écrou {}.", nut.title),
            None => "Cette taille n'est pas dans la table des écrous.".to_string(),
        };
    }
    texte_vis(values, size, nut, metric)
}

fn texte_vis(values: &Value, size: &str, nut: Option<&tables::Nut>, metric: bool) -> String {
    let head = champ(values, "tete", "cylindrique");
    let title = nut.map(|nut| nut.title).unwrap_or(size);
    let mut lines = Vec::new();
    if head == "sixpans" {
        let standard = if metric { "ISO 4017" } else { "ASME B18.2.1" };
        let cle = nut.map(ouverture_tete).unwrap_or_else(|| "—".to_string());
        lines.push(format!("Vis {title}, tête six pans."));
        match nut {
            Some(nut) if tete_differente(nut) => lines.push(format!(
                "Clé de manœuvre : {cle} ({standard}). L'écrou prend une autre clé : {}.",
                ouverture(nut)
            )),
            _ => lines.push(format!(
                "Clé de manœuvre : {cle} ({standard}), la même que pour tenir l'écrou."
            )),
        }
    } else {
        let drive = empreinte(values, metric);
        let drive_name = nom_empreinte(drive);
        match vis(size, drive, head) {
            Some(row) => {
                lines.push(format!(
                    "Vis {title}, tête {}, {drive_name}.",
                    nom_tete(head)
                ));
                lines.push(format!(
                    "Clé de manœuvre : {} ({}).",
                    row.key, row.standard
                ));
            }
            None => {
                lines.push(format!(
                    "Vis {title} : la tête {} en {drive_name} n'est pas dans la norme citée ici.",
                    nom_tete(head)
                ));
            }
        }
        let autres = autres_tetes(size, drive, head);
        if !autres.is_empty() {
            lines.push(autres);
        }
    }
    lines.join(" ")
}

fn autres_tetes(size: &str, drive: &str, selected: &str) -> String {
    let mut parts = Vec::new();
    for head in ["cylindrique", "fraisee", "plate"] {
        if head == selected {
            continue;
        }
        let nom = nom_tete(head);
        match vis(size, drive, head) {
            Some(row) => parts.push(format!("{nom} {}", row.key)),
            None => parts.push(format!("{nom} : pas dans la norme")),
        }
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("Ailleurs : {}.", parts.join(", "))
    }
}

fn texte_cle(id: &str, metric: bool) -> String {
    let found: Vec<&tables::Nut> = tables::NUTS
        .iter()
        .filter(|nut| metric == nut.id.starts_with("iso-") && flats_id(nut.flats) == id)
        .collect();
    if found.is_empty() {
        if tables::CLEFS_DIN.iter().any(|mm| flats_id(*mm) == id) {
            return format!("La clé {id} mm est une ouverture DIN 475-1. Aucun écrou six pans ISO n'utilise cette clé.");
        }
        return "Cette clé ne correspond à aucun écrou de la table.".to_string();
    }
    let cle = ouverture(found[0]);
    let noms = found
        .iter()
        .map(|nut| format!("l'écrou {} (vis {}, {})", nut.title, nut.title, diametre(nut)))
        .collect::<Vec<_>>()
        .join(" et ");
    format!("La clé {cle} tient {noms}.")
}

fn taille_vis(nut: &tables::Nut) -> &str {
    let rest = nut.id.split_once('-').map(|(_, rest)| rest).unwrap_or(nut.id);
    rest.trim_end_matches("-din").trim_end_matches("-embase")
}

fn empreinte_choisie<'a>(values: &'a Value, metric: bool) -> &'a str {
    if metric {
        champ(values, "embout_m", "2,5 mm")
    } else {
        champ(values, "embout_p", "3/16 po")
    }
}

fn size_rank(size: &str) -> (u8, i64) {
    let milli = |text: &str| (text.parse::<f64>().unwrap_or(0.0) * 1000.0) as i64;
    if let Some(rest) = size.strip_prefix('m') {
        (0, milli(rest))
    } else if let Some(rest) = size.strip_prefix('n') {
        (1, rest.parse::<i64>().unwrap_or(0))
    } else if let Some((num, den)) = size.split_once('-') {
        let value = num.parse::<f64>().unwrap_or(0.0) / den.parse::<f64>().unwrap_or(1.0);
        (2, (value * 1000.0) as i64)
    } else {
        (2, milli(size))
    }
}

fn etiquette_tetes(mut heads: Vec<&str>) -> String {
    heads.sort_by_key(|head| match *head {
        "cylindrique" => 0,
        "fraisee" => 1,
        "plate" => 2,
        _ => 3,
    });
    heads.dedup();
    let noms: Vec<&str> = heads.iter().copied().map(nom_tete).collect();
    match noms.as_slice() {
        [] => String::new(),
        [seul] => (*seul).to_string(),
        [gauche, droite] => format!("{gauche} et {droite}"),
        _ => {
            let (last, rest) = noms.split_last().unwrap();
            format!("{} et {last}", rest.join(", "))
        }
    }
}

fn famille_tete(values: &Value) -> &'static [&'static str] {
    match champ(values, "famille", "pleine") {
        "fraisee" => &["fraisee", "plate"],
        _ => &["cylindrique"],
    }
}

fn correspondances(key: &str, metric: bool, famille: &[&str]) -> Vec<(String, String, String)> {
    let mut sizes: Vec<&str> = Vec::new();
    let mut heads: Vec<Vec<&str>> = Vec::new();
    for row in tables::SCREWS {
        if row.key != key || row.size.starts_with('m') != metric || !famille.contains(&row.head) {
            continue;
        }
        if let Some(index) = sizes.iter().position(|size| *size == row.size) {
            heads[index].push(row.head);
        } else {
            sizes.push(row.size);
            heads.push(vec![row.head]);
        }
    }
    let mut index: Vec<usize> = (0..sizes.len()).collect();
    index.sort_by_key(|item| size_rank(sizes[*item]));
    index
        .into_iter()
        .map(|item| {
            let size = sizes[item];
            let nut = ecrou_de(size);
            let nom = nut.map(|nut| court(nut.title)).unwrap_or(size);
            let tetes = etiquette_tetes(heads[item].clone());
            let clef = nut.map(ouverture).unwrap_or_else(|| "—".to_string());
            (format!("{nom} {tetes}"), nom.to_string(), clef)
        })
        .collect()
}

fn court(title: &str) -> &str {
    title.split_once(" (").map(|(nom, _)| nom).unwrap_or(title)
}

fn joindre(items: &[String]) -> String {
    if items.is_empty() {
        "—".to_string()
    } else {
        items.join(" · ")
    }
}

fn vis(size: &str, drive: &str, head: &str) -> Option<&'static tables::Screw> {
    tables::SCREWS
        .iter()
        .find(|row| row.size == size && row.drive == drive && row.head == head)
}

fn taille_choisie<'a>(values: &'a Value, metric: bool) -> &'a str {
    let ecrou = champ(values, "depart", "vis") == "ecrou";
    if metric {
        champ(values, if ecrou { "ecrou_m" } else { "taille_m" }, "m3")
    } else {
        champ(values, if ecrou { "ecrou_p" } else { "taille_p" }, "1-4")
    }
}

fn ecrous_de_clef(id: &str, metric: bool) -> Vec<&'static tables::Nut> {
    tables::NUTS
        .iter()
        .filter(|nut| metric == nut.id.starts_with("iso-") && flats_id(nut.flats) == id)
        .collect()
}

fn ecrou_de(size: &str) -> Option<&'static tables::Nut> {
    let id = if size.starts_with('m') {
        format!("iso-{size}")
    } else {
        format!("asme-{size}")
    };
    tables::NUTS.iter().find(|nut| nut.id == id)
}

fn ouverture(nut: &tables::Nut) -> String {
    let mm = mm(nut.flats);
    if nut.wrench.is_empty() {
        mm
    } else {
        format!("{} ({mm})", nut.wrench)
    }
}

fn ouverture_tete(nut: &tables::Nut) -> String {
    match tables::TETES_SIX_PANS.iter().find(|tete| tete.id == nut.id) {
        Some(tete) => format!("{} ({})", tete.wrench, mm(tete.flats)),
        None => ouverture(nut),
    }
}

fn tete_differente(nut: &tables::Nut) -> bool {
    tables::TETES_SIX_PANS.iter().any(|tete| tete.id == nut.id)
}

fn diametre(nut: &tables::Nut) -> String {
    mm(nut.thread)
}

fn embout_court(values: &Value, size: &str, metric: bool) -> String {
    let head = champ(values, "tete", "cylindrique");
    if head == "sixpans" {
        return ecrou_de(size)
            .map(|nut| format!("clé {}", ouverture_tete(nut)))
            .unwrap_or_else(|| "—".to_string());
    }
    let drive = empreinte(values, metric);
    match vis(size, drive, head) {
        Some(row) => format!("embout {}", row.key),
        None => "pas dans la norme".to_string(),
    }
}

fn empreinte<'a>(values: &'a Value, _metric: bool) -> &'a str {
    champ(values, "entrainement", "sixpans")
}

fn nom_empreinte(drive: &str) -> &'static str {
    match drive {
        "torx" => "Torx",
        "phillips" => "Phillips",
        "pozidriv" => "Pozidriv",
        _ => "Allen",
    }
}

fn nom_tete(head: &str) -> &'static str {
    match head {
        "fraisee" => "fraisée",
        "plate" => "plate",
        "sixpans" => "six pans",
        _ => "cylindrique",
    }
}

fn par_empreinte(depart: &str) -> bool {
    depart == "cle_vis" || depart == "embout"
}

fn champs(values: &Value) -> Value {
    let depart = champ(values, "depart", "vis");
    let metric = champ(values, "systeme", "metrique") != "pouces";
    let head = champ(values, "tete", "cylindrique");
    let vis_depart = depart == "vis";
    let ecrou = depart == "ecrou";
    let cle = depart == "cle";
    let embout = par_empreinte(depart);
    let show_drive = vis_depart && head != "sixpans";
    let size = taille_choisie(values, metric);
    let nut = ecrou_de(size);
    let cle_id = if metric {
        champ(values, "cle_m", "5.5")
    } else {
        champ(values, "cle_p", "11.13")
    };
    let tenus = ecrous_de_clef(cle_id, metric);
    let answer = texte(values);
    let mut reply = serde_json::Map::new();
    reply.insert("entrainement".into(), json!({"visible": show_drive}));
    let rows = [
        ("taille_m", !cle && !embout && !ecrou && metric),
        ("taille_p", !cle && !embout && !ecrou && !metric),
        ("ecrou_m", ecrou && metric),
        ("ecrou_p", ecrou && !metric),
        ("embout_m", embout && metric),
        ("embout_p", embout && !metric),
        ("cle_m", cle && metric),
        ("cle_p", cle && !metric),
    ];
    for (key, shown) in rows {
        let mut patch = serde_json::Map::new();
        patch.insert("visible".into(), json!(shown));
        if shown {
            patch.insert("hint".into(), json!(answer.clone()));
        }
        reply.insert(key.into(), Value::Object(patch));
    }
    let trouves = if embout {
        correspondances(empreinte_choisie(values, metric), metric, famille_tete(values))
    } else {
        Vec::new()
    };
    resultat(&mut reply, "suite", vis_depart, nut.map(|item| format!("{}, clé {}", item.title, ouverture(item))).unwrap_or_else(|| "—".to_string()));
    resultat(&mut reply, "embout_vu", vis_depart, embout_court(values, size, metric));
    let tailles_cle = if tenus.is_empty() {
        "—".to_string()
    } else {
        tenus.iter().map(|item| court(item.title).to_string()).collect::<Vec<_>>().join(" et ")
    };
    let vis_sortie = if embout {
        joindre(&trouves.iter().map(|item| item.0.clone()).collect::<Vec<_>>())
    } else if cle {
        tailles_cle.clone()
    } else {
        nut.map(|item| item.title.to_string()).unwrap_or_else(|| "—".to_string())
    };
    resultat(&mut reply, "out_vis", ecrou || embout, vis_sortie);
    resultat(&mut reply, "out_vis_cle", cle, tailles_cle.clone());
    let taille_ecrou = if embout {
        joindre(&trouves.iter().map(|item| item.1.clone()).collect::<Vec<_>>())
    } else {
        tailles_cle
    };
    resultat(&mut reply, "out_ecrou", embout || cle, taille_ecrou);
    let clef_sortie = if embout {
        let toutes_pareilles = trouves.windows(2).all(|pair| pair[0].2 == pair[1].2);
        if trouves.is_empty() {
            "—".to_string()
        } else if toutes_pareilles {
            trouves[0].2.clone()
        } else {
            joindre(&trouves.iter().map(|item| format!("{} : {}", item.1, item.2)).collect::<Vec<_>>())
        }
    } else {
        nut.map(ouverture).unwrap_or_else(|| "—".to_string())
    };
    let montrer_clef = (embout || ecrou) && !clef_sortie.is_empty();
    resultat(&mut reply, "out_cle_ecrou", montrer_clef, clef_sortie);
    let depuis_ecrou = cle || ecrou;
    let pour_empreinte: Vec<&tables::Nut> = if cle {
        tenus.clone()
    } else if ecrou {
        nut.into_iter().collect()
    } else {
        Vec::new()
    };
    let (choix, valeur, tetes) = if depuis_ecrou {
        choix_empreinte(&pour_empreinte, values)
    } else {
        (Vec::new(), String::new(), Vec::new())
    };
    reponse_empreinte(&mut reply, choix, depuis_ecrou);
    reponse_tete(&mut reply, tetes, depuis_ecrou);
    resultat(&mut reply, "out_cle_embout", depuis_ecrou, valeur);
    Value::Object(reply)
}

fn reponse_empreinte(reply: &mut serde_json::Map<String, Value>, choix: Vec<&str>, shown: bool) {
    let mut patch = serde_json::Map::new();
    patch.insert("visible".into(), json!(shown));
    if shown {
        patch.insert("choices".into(), json!(choix));
    }
    reply.insert("empreinte_cle".into(), Value::Object(patch));
}

fn choix_empreinte(nuts: &[&tables::Nut], values: &Value) -> (Vec<&'static str>, String, Vec<&'static str>) {
    let mut choix = vec!["tout"];
    let mut lignes = Vec::new();
    if !nuts.is_empty() {
        choix.push("externe");
        lignes.push(("externe", taille_externe(nuts, false), taille_externe(nuts, true)));
    }
    for (id, court_nom) in [
        ("sixpans", "Allen"),
        ("torx", ""),
        ("phillips", ""),
        ("pozidriv", ""),
    ] {
        if let Some((court, detail)) = taille_drive(nuts, id, court_nom) {
            choix.push(id);
            lignes.push((id, court, detail));
        }
    }
    let choisi = champ(values, "empreinte_cle", "tout");
    if choisi == "tout" || choisi == "externe" || lignes.iter().all(|(id, _, _)| *id != choisi) {
        let valeur = if lignes.is_empty() {
            "—".to_string()
        } else if choisi == "externe" {
            lignes.into_iter().find(|(id, _, _)| *id == "externe").map(|(_, _, detail)| detail).unwrap_or_else(|| "—".to_string())
        } else {
            lignes.iter().map(|(_, court, _)| court.as_str()).collect::<Vec<_>>().join(" ")
        };
        return (choix, valeur, Vec::new());
    }
    let tetes = tetes_disponibles(nuts, choisi);
    let plusieurs = cles_distinctes(nuts, choisi);
    let demandee = champ(values, "tete_embout", "pleine");
    let retenue = if tetes.iter().any(|id| *id == demandee) {
        demandee
    } else {
        tetes.first().copied().unwrap_or("pleine")
    };
    let valeur = taille_une_tete(nuts, choisi, tete_norme(retenue));
    let visibles = if plusieurs { tetes } else { Vec::new() };
    (choix, valeur, visibles)
}

fn tete_norme(id: &str) -> &'static str {
    match id {
        "plate" => "plate",
        "fraisee" => "fraisee",
        _ => "cylindrique",
    }
}

fn tetes_disponibles(nuts: &[&tables::Nut], drive: &str) -> Vec<&'static str> {
    ["pleine", "plate", "fraisee"]
        .into_iter()
        .filter(|id| {
            let head = tete_norme(id);
            nuts.iter().any(|nut| vis(taille_vis(nut), drive, head).is_some())
        })
        .collect()
}

fn cles_distinctes(nuts: &[&tables::Nut], drive: &str) -> bool {
    let mut vues = Vec::new();
    for id in ["pleine", "plate", "fraisee"] {
        for nut in nuts {
            if let Some(row) = vis(taille_vis(nut), drive, tete_norme(id)) {
                if !vues.iter().any(|item: &String| item == row.key) {
                    vues.push(row.key.to_string());
                }
            }
        }
    }
    vues.len() > 1
}

fn taille_une_tete(nuts: &[&tables::Nut], drive: &str, head: &str) -> String {
    let mut parts = Vec::new();
    for nut in nuts {
        let Some(row) = vis(taille_vis(nut), drive, head) else {
            continue;
        };
        if nuts.len() == 1 {
            parts.push(row.key.to_string());
        } else {
            parts.push(format!("{} {}", court(nut.title), row.key));
        }
    }
    if parts.is_empty() {
        "—".to_string()
    } else {
        parts.join(" · ")
    }
}

fn reponse_tete(reply: &mut serde_json::Map<String, Value>, choix: Vec<&str>, shown: bool) {
    let mut patch = serde_json::Map::new();
    let visible = shown && choix.len() > 1;
    patch.insert("visible".into(), json!(visible));
    if visible {
        patch.insert("choices".into(), json!(choix));
    }
    reply.insert("tete_embout".into(), Value::Object(patch));
}

fn taille_externe(nuts: &[&tables::Nut], detail: bool) -> String {
    let une = |nut: &tables::Nut| ouverture_tete(nut);
    if nuts.len() == 1 {
        let cle = une(nuts[0]);
        if detail {
            format!("{cle}, douille ou pipe")
        } else {
            cle_courte(&cle)
        }
    } else if detail {
        nuts.iter().map(|nut| format!("{} : {}", court(nut.title), une(nut))).collect::<Vec<_>>().join(" · ")
    } else {
        nuts.iter().map(|nut| format!("{} {}", court(nut.title), une(nut))).collect::<Vec<_>>().join(" · ")
    }
}

fn taille_drive(nuts: &[&tables::Nut], drive: &str, nom: &str) -> Option<(String, String)> {
    let mut parts = Vec::new();
    for nut in nuts {
        let size = taille_vis(nut);
        let groups = groupes_cle(size, drive);
        if groups.is_empty() {
            continue;
        }
        let detail = if groups.len() == 1 {
            groups[0].1.clone()
        } else {
            let mut bits = vec![groups[0].1.clone()];
            for (tete, key) in groups.iter().skip(1) {
                bits.push(format!("{} {key}", tete.replace(" et plate", "")));
            }
            bits.join(", ")
        };
        if nuts.len() == 1 {
            parts.push(detail);
        } else {
            parts.push(format!("{} : {detail}", court(nut.title)));
        }
    }
    if parts.is_empty() {
        None
    } else {
        let detail = parts.join(" · ");
        let premiere = size_groups(nuts, drive).into_iter().next().map(|(_, key)| cle_courte(&key)).unwrap_or_default();
        let court = if nom.is_empty() { premiere } else { format!("{nom} {premiere}") };
        Some((court, detail))
    }
}

fn cle_courte(key: &str) -> String {
    key.trim_end_matches(" mm").to_string()
}

fn size_groups(nuts: &[&tables::Nut], drive: &str) -> Vec<(String, String)> {
    nuts.first().map(|nut| {
        let size = taille_vis(nut);
        groupes_cle(size, drive)
    }).unwrap_or_default()
}

fn groupes_cle(size: &str, drive: &str) -> Vec<(String, String)> {
    let mut groups: Vec<(Vec<&str>, String)> = Vec::new();
    for head in ["cylindrique", "fraisee", "plate"] {
        let Some(row) = vis(size, drive, head) else {
            continue;
        };
        if let Some(group) = groups.iter_mut().find(|item| item.1 == row.key) {
            group.0.push(head);
        } else {
            groups.push((vec![head], row.key.to_string()));
        }
    }
    groups
        .into_iter()
        .map(|(heads, key)| {
            let noms = heads.iter().copied().map(tete_courte).collect::<Vec<_>>().join(" et ");
            (noms, key)
        })
        .collect()
}

fn tete_courte(head: &str) -> &'static str {
    match head {
        "fraisee" => "fraisée",
        "plate" => "plate",
        _ => "pleine",
    }
}

fn resultat(reply: &mut serde_json::Map<String, Value>, key: &str, shown: bool, value: String) {
    resultat_note(reply, key, shown, value, "");
}

fn resultat_note(reply: &mut serde_json::Map<String, Value>, key: &str, shown: bool, value: String, note: &str) {
    let mut patch = serde_json::Map::new();
    patch.insert("visible".into(), json!(shown));
    if shown {
        patch.insert("value".into(), json!(value));
        if !note.is_empty() {
            patch.insert("hint".into(), json!(note));
        }
    }
    reply.insert(key.into(), Value::Object(patch));
}

fn champ<'a>(values: &'a Value, key: &str, default: &'a str) -> &'a str {
    values.get(key).and_then(Value::as_str).filter(|text| !text.is_empty()).unwrap_or(default)
}

fn flats_id(mm: f64) -> String {
    let text = format!("{mm:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn mm(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{} mm", text.replace('.', ","))
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);
