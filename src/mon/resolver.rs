use crate::mon::ast::{MonDocument, MonValueKind};
use crate::mon::parser::{ParseError, Parser};
use miette::{Diagnostic, NamedSource, SourceSpan};
use path_clean::PathClean;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error, Diagnostic)]
pub enum ResolverError {
    #[error("Parse error")]
    #[diagnostic(code(mycelc::mon::resolver::parse_error))]
    Parse {
        #[source]
        error: ParseError,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("here")]
        span: SourceSpan,
    },

    #[error("File not found: {path}")]
    #[diagnostic(code(mycelc::mon::resolver::file_not_found))]
    FileNotFound {
        path: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("imported here")]
        span: SourceSpan,
    },

    #[error("Root file not found: {path}")]
    #[diagnostic(code(mycelc::mon::resolver::root_file_not_found))]
    RootFileNotFound { path: String },

    #[error("Circular dependency detected")]
    #[diagnostic(code(mycelc::mon::resolver::circular_dependency))]
    CircularDependency {
        path: String,
        #[source_code]
        src: Arc<NamedSource<String>>,
        #[label("import causing cycle")]
        span: SourceSpan,
    },
}

pub struct Resolver {
    pub cache: HashMap<PathBuf, Arc<MonDocument<'static>>>,
}

impl Default for Resolver {
    fn default() -> Self {
        Self::new()
    }
}

impl Resolver {
    pub fn new() -> Self {
        Resolver {
            cache: HashMap::new(),
        }
    }

    pub fn resolve(
        &mut self,
        root_path: &Path,
    ) -> Result<Arc<MonDocument<'static>>, ResolverError> {
        let mut resolution_stack = Vec::new();
        self.load_and_parse(root_path, &mut resolution_stack, None)
    }

    fn load_and_parse(
        &mut self,
        path: &Path,
        resolution_stack: &mut Vec<PathBuf>,
        import_span: Option<(SourceSpan, Arc<NamedSource<String>>)>, // Span of the import statement
    ) -> Result<Arc<MonDocument<'static>>, ResolverError> {
        let canonical_path = path.to_path_buf().clean();

        if let Some(cached) = self.cache.get(&canonical_path) {
            return Ok(cached.clone());
        }

        if resolution_stack.contains(&canonical_path) {
            let (span, src) = import_span.unwrap();
            return Err(ResolverError::CircularDependency {
                path: canonical_path.to_string_lossy().to_string(),
                src,
                span,
            });
        }

        let source_str = match fs::read_to_string(&canonical_path) {
            Ok(s) => s,
            Err(_) => {
                if let Some((span, src)) = import_span {
                    return Err(ResolverError::FileNotFound {
                        path: canonical_path.to_string_lossy().to_string(),
                        src,
                        span,
                    });
                } else {
                    return Err(ResolverError::RootFileNotFound {
                        path: canonical_path.to_string_lossy().to_string(),
                    });
                }
            }
        };

        let source: Arc<NamedSource<String>> = Arc::new(NamedSource::new(
            canonical_path.to_string_lossy(),
            source_str.clone(),
        ));
        let leaked_source: &'static str = Box::leak(source_str.into_boxed_str());

        let mut parser = Parser::new(leaked_source);
        let doc = match parser.parse_document() {
            Ok(doc) => Arc::new(doc),
            Err(err) => {
                return Err(ResolverError::Parse {
                    error: err.value,
                    src: source.clone(),
                    span: (err.span.start, err.span.end - err.span.start).into(),
                });
            }
        };

        resolution_stack.push(canonical_path.clone());

        self.walk_imports(&doc.value, &canonical_path, resolution_stack, source)?;

        resolution_stack.pop();

        self.cache.insert(canonical_path.clone(), doc.clone());

        Ok(doc)
    }

    fn walk_imports(
        &mut self,
        value: &crate::mon::ast::MonValue,
        current_path: &Path,
        resolution_stack: &mut Vec<PathBuf>,
        source: Arc<NamedSource<String>>,
    ) -> Result<(), ResolverError> {
        match &value.kind {
            MonValueKind::Object(members) => {
                for member in members {
                    if let crate::mon::ast::Member::Pair { key, value } = member {
                        self.walk_imports(key, current_path, resolution_stack, source.clone())?;
                        self.walk_imports(value, current_path, resolution_stack, source.clone())?;
                    }
                }
            }
            MonValueKind::Array(elements) => {
                for element in elements {
                    self.walk_imports(element, current_path, resolution_stack, source.clone())?;
                }
            }
            MonValueKind::Import(import_path) => {
                let parent = current_path.parent().unwrap_or_else(|| Path::new(""));
                let next_path = parent.join(import_path);
                let span = (value.span.start, value.span.end - value.span.start).into();
                self.load_and_parse(&next_path, resolution_stack, Some((span, source.clone())))?;
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn resolve_success() {
        let mut resolver = Resolver::new();
        let root_path = Path::new("test_files/mon/resolve_root.mon");
        let result = resolver.resolve(root_path);
        assert!(result.is_ok());

        // Check that all files were cached
        assert!(
            resolver.cache.contains_key(
                Path::new("test_files/mon/resolve_root.mon")
                    .clean()
                    .as_path()
            )
        );
        assert!(
            resolver
                .cache
                .contains_key(Path::new("test_files/mon/resolve_a.mon").clean().as_path())
        );
        assert!(
            resolver
                .cache
                .contains_key(Path::new("test_files/mon/resolve_b.mon").clean().as_path())
        );
        assert!(
            resolver.cache.contains_key(
                Path::new("test_files/mon/resolve_nested.mon")
                    .clean()
                    .as_path()
            )
        );
    }

    #[test]
    fn resolve_circular_dependency() {
        let mut resolver = Resolver::new();
        let root_path = Path::new("test_files/mon/circ_a.mon");
        let result = resolver.resolve(root_path);
        assert!(result.is_err());

        assert!(
            result
                .err()
                .unwrap()
                .to_string()
                .contains("Circular dependency detected")
        );
    }

    #[test]
    fn resolve_file_not_found() {
        let mut resolver = Resolver::new();
        let root_path = Path::new("test_files/mon/non_existent_root.mon");
        let result = resolver.resolve(root_path);
        assert!(result.is_err());
        match result.err().unwrap() {
            ResolverError::RootFileNotFound { .. } => {}
            _ => panic!("Expected RootFileNotFound error"),
        }
    }
}
