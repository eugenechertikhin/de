use serde::{Deserialize, Serialize};
use std::{borrow::Cow, path::PathBuf};

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Session {
    pub projects: Vec<Project>,
    pub recent: Vec<PathBuf>,
}

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Project {
    pub path: PathBuf,
    pub files: Vec<PathBuf>,
    pub windows: Vec<String>,
}

impl Project {
    pub fn name(&self) -> Cow<'_, str> {
        self.path
            .file_name()
            .unwrap_or(self.path.as_os_str())
            .to_string_lossy()
    }
}

impl Session {
    pub fn open(&mut self, path: &std::path::Path) -> std::io::Result<PathBuf> {
        let path = path.canonicalize()?;
        if !path.is_dir() {
            return Err(std::io::ErrorKind::NotADirectory.into());
        }
        if !self.projects.iter().any(|p| p.path == path) {
            self.projects.push(Project {
                path: path.clone(),
                ..Default::default()
            });
        }
        self.recent.retain(|p| p != &path);
        self.recent.insert(0, path.clone());
        Ok(path)
    }

    pub fn close(&mut self, path: &std::path::Path) {
        self.projects.retain(|p| p.path != path);
    }

    pub fn owner(&self, file: &std::path::Path) -> Option<&Project> {
        self.projects
            .iter()
            .filter(|p| file.starts_with(&p.path))
            .max_by_key(|p| p.path.components().count())
    }
}
pub fn children(dir: &std::path::Path) -> std::io::Result<Vec<(bool, PathBuf)>> {
    let mut entries = std::fs::read_dir(dir)?
        .map(|entry| {
            let entry = entry?;
            Ok((entry.file_type()?.is_dir(), entry.path()))
        })
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by(|(ad, a), (bd, b)| bd.cmp(ad).then_with(|| a.cmp(b)));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_uses_last_directory() {
        let project = Project {
            path: "workspace/books/".into(),
            ..Default::default()
        };
        assert_eq!(project.name(), "books");
    }

    #[test]
    fn recent_is_unique_and_survives_close() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = Session::default();
        let a = session.open(dir.path()).unwrap();
        let nested = a.join("nested");
        std::fs::create_dir(&nested).unwrap();
        let b = session.open(&nested).unwrap();
        session.open(&a).unwrap();
        assert_eq!(session.recent, vec![a.clone(), b.clone()]);
        assert_eq!(session.projects.len(), 2);
        assert_eq!(session.owner(&b.join("main.rs")).unwrap().path, b);
        session.close(&a);
        assert_eq!(session.projects.len(), 1);
        assert_eq!(session.recent[0], a);
    }

    #[test]
    fn cannot_open_file_as_project() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let mut session = Session::default();
        assert!(session.open(file.path()).is_err());
        assert_eq!(session, Session::default());
    }
}
