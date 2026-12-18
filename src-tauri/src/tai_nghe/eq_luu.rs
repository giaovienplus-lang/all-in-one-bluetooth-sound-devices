//! Lưu đường cong EQ đã áp dụng lần cuối cho từng tai nghe (theo địa chỉ) vào `eq.json` trong thư mục dữ liệu app.

use super::EqDaLuu;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct EqLuu {
    tep: Option<PathBuf>,
}

impl EqLuu {
    pub fn new(tep: Option<PathBuf>) -> Self {
        EqLuu { tep }
    }

    fn doc_het(&self) -> BTreeMap<String, EqDaLuu> {
        self.tep
            .as_ref()
            .and_then(|t| std::fs::read_to_string(t).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn doc(&self, dia_chi: &str) -> Option<EqDaLuu> {
        self.doc_het().remove(dia_chi)
    }

    /// Ghi (Some) hoặc xóa (None) đường cong của một tai nghe.
    pub fn ghi(&self, dia_chi: &str, eq: Option<&EqDaLuu>) -> Result<(), String> {
        let Some(tep) = &self.tep else { return Ok(()) };
        let mut m = self.doc_het();
        match eq {
            Some(e) => m.insert(dia_chi.to_string(), e.clone()),
            None => m.remove(dia_chi),
        };
        if let Some(cha) = tep.parent() {
            std::fs::create_dir_all(cha).map_err(|e| format!("Không tạo được thư mục lưu EQ: {e}"))?;
        }
        let tam = tep.with_extension("json.tmp");
        let s = serde_json::to_string_pretty(&m).map_err(|e| e.to_string())?;
        std::fs::write(&tam, s).and_then(|_| std::fs::rename(&tam, tep)).map_err(|e| format!("Không lưu được EQ: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ghi_doc_xoa() {
        let dir = std::env::temp_dir().join(format!("tai-nghe-eq-test-{}", std::process::id()));
        let luu = EqLuu::new(Some(dir.join("eq.json")));
        assert_eq!(luu.doc("AA"), None);
        let e = EqDaLuu { preset: None, gains: Some(vec![1, 0, 0, 0, 0, 0, 0, -1]) };
        luu.ghi("AA", Some(&e)).unwrap();
        luu.ghi("BB", Some(&EqDaLuu { preset: Some("Bass boost".into()), gains: None })).unwrap();
        assert_eq!(luu.doc("AA"), Some(e));
        luu.ghi("AA", None).unwrap();
        assert_eq!(luu.doc("AA"), None);
        assert!(luu.doc("BB").is_some());
        let _ = std::fs::remove_dir_all(dir);
    }
}
