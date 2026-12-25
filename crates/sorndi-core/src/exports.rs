/// Escapes HTML special characters so exported local HTML files are safe offline.
pub fn escape_html(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreboardEntry {
    pub student_number: String,
    pub display_name: String,
    pub total_pct: Option<f64>,
    pub grade_label: String,
}

/// Renders a self-contained offline HTML scoreboard file (zero external network/CDN refs).
pub fn render_local_scoreboard_html(
    class_title: &str,
    term: &str,
    entries: &[ScoreboardEntry],
) -> String {
    let mut rows = String::new();
    for e in entries {
        let pct_text = match e.total_pct {
            Some(v) => format!("{v:.1}%"),
            None => "ยังไม่บันทึก".to_string(),
        };
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            escape_html(&e.student_number),
            escape_html(&e.display_name),
            escape_html(&pct_text),
            escape_html(&e.grade_label),
        ));
    }
    format!(
        "<!doctype html>\n<html lang=\"th\"><head><meta charset=\"utf-8\">\
         <title>{title}</title>\
         <style>body{{font-family:sans-serif;max-width:860px;margin:24px auto;padding:0 16px}}\
         table{{width:100%;border-collapse:collapse}}th,td{{border:1px solid #ccc;padding:8px;text-align:left}}\
         .sig{{display:flex;justify-content:space-between;margin-top:48px}}</style></head><body>\
         <h1>{title}</h1><p>{term}</p>\
         <table><thead><tr><th>เลขที่</th><th>ชื่อ-นามสกุล</th><th>คะแนนรวม</th><th>เกรด</th></tr></thead>\
         <tbody>{rows}</tbody></table>\
         <div class=\"sig\"><div>ลงชื่อครูผู้สอน ........................................</div>\
         <div>ลงชื่อหัวหน้ากลุ่มสาระ ........................................</div></div>\
         </body></html>\n",
        title = escape_html(class_title),
        term = escape_html(term),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkHubItem {
    pub title: String,
    pub url: String,
    pub description: String,
}

/// Renders a self-contained offline HTML classroom link-hub file (locked decision: local HTML export).
pub fn render_local_link_hub_html(
    teacher_name: &str,
    hub_title: &str,
    items: &[LinkHubItem],
) -> String {
    let mut cards = String::new();
    for item in items {
        let safe_url = if item.url.starts_with("https://") || item.url.starts_with("http://") {
            escape_html(&item.url)
        } else {
            "#".to_string()
        };
        cards.push_str(&format!(
            "<a class=\"card\" href=\"{url}\" rel=\"noopener noreferrer\"><h2>{title}</h2><p>{desc}</p></a>\n",
            url = safe_url,
            title = escape_html(&item.title),
            desc = escape_html(&item.description),
        ));
    }
    format!(
        "<!doctype html>\n<html lang=\"th\"><head><meta charset=\"utf-8\">\
         <title>{title}</title>\
         <style>body{{font-family:sans-serif;max-width:680px;margin:24px auto;padding:0 16px}}\
         .card{{display:block;border:1px solid #ddd;border-radius:8px;padding:12px 16px;margin:12px 0;text-decoration:none;color:#111}}\
         </style></head><body><h1>{title}</h1><p>{teacher}</p>{cards}</body></html>\n",
        title = escape_html(hub_title),
        teacher = escape_html(teacher_name),
    )
}
