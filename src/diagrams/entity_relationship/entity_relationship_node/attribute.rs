//! Submodule defining an attribute of an Entity-Relationship (ER) node
//! for the entity-relationship diagram in Mermaid syntax.

use alloc::{collections::BTreeSet, string::String};
use core::fmt::Display;

use crate::errors::NodeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Key marker of an entity-relationship attribute. An attribute writes its
/// keys in the order of these variants.
pub enum EntityRelationshipKey {
    /// Primary key, written `PK`.
    PrimaryKey,
    /// Foreign key, written `FK`.
    ForeignKey,
    /// Unique key, written `UK`.
    UniqueKey,
}

impl Display for EntityRelationshipKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::PrimaryKey => "PK",
            Self::ForeignKey => "FK",
            Self::UniqueKey => "UK",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
/// Struct representing an attribute of an entity-relationship node.
///
/// # Examples
///
/// ```rust
/// use mermaid_builder::diagrams::entity_relationship::{
///     EntityRelationshipAttribute, EntityRelationshipKey,
/// };
///
/// # fn main() -> Result<(), mermaid_builder::NodeError> {
/// let attribute = EntityRelationshipAttribute::new("uuid", "organization_id")?
///     .with_key(EntityRelationshipKey::ForeignKey)
///     .with_key(EntityRelationshipKey::PrimaryKey)
///     .with_comment("tenant")?;
/// assert_eq!(attribute.to_string(), r#"uuid organization_id PK, FK "tenant""#);
/// # Ok(())
/// # }
/// ```
pub struct EntityRelationshipAttribute {
    /// The name of the attribute.
    name: String,
    /// The type of the attribute.
    attribute_type: String,
    /// The key markers of the attribute.
    keys: BTreeSet<EntityRelationshipKey>,
    /// The comment of the attribute.
    comment: Option<String>,
}

/// Returns whether `character` is whitespace for the ECMAScript `\s` class
/// that the Mermaid lexer uses.
fn is_ecmascript_whitespace(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n'
            | '\u{b}'
            | '\u{c}'
            | '\r'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    ) || ('\u{2000}'..='\u{200a}').contains(&character)
}

/// Returns whether `character` is an ECMAScript line terminator, which the
/// `.` of a Mermaid lexer rule does not match.
fn is_ecmascript_line_terminator(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Returns whether the Mermaid entity relationship lexer reads `word` as one
/// attribute word, which its whitespace rule `\s+` and its key rule
/// `\b(PK|FK|UK)\b` would otherwise take first.
fn is_attribute_word(word: &str) -> bool {
    let mut characters = word.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    // The lexer is case-insensitive, so `µ` matches `\u00C0-\uFFFF` through
    // its upper case `Μ`.
    let is_wide = |character: char| character >= '\u{c0}' || character == 'µ';
    if is_ecmascript_whitespace(first)
        || !(first == '*' || first == '_' || first.is_ascii_alphabetic() || is_wide(first))
    {
        return false;
    }
    if !characters.all(|character| {
        character.is_ascii_alphanumeric()
            || matches!(character, '-' | '_' | '[' | ']' | '(' | ')' | '.' | ',' | '*')
            || is_wide(character)
    }) {
        return false;
    }
    let is_key_word = ["pk", "fk", "uk"].iter().any(|key| {
        word.get(..2).is_some_and(|prefix| prefix.eq_ignore_ascii_case(key))
            && !word[2..]
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
    });
    !is_key_word
}

/// Returns whether the Mermaid entity relationship lexer reads `comment`
/// between double quotes as one comment, which its tilde rule
/// `([^\s]*)[~].*[~]([^\s]*)` would otherwise take first.
fn is_attribute_comment(comment: &str) -> bool {
    if comment.contains('"') {
        return false;
    }
    let first_run_end = comment.find(is_ecmascript_whitespace).unwrap_or(comment.len());
    let Some(first_tilde) = comment[..first_run_end].find('~') else {
        return true;
    };
    !comment[first_tilde + 1..]
        .chars()
        .take_while(|&character| !is_ecmascript_line_terminator(character))
        .any(|character| character == '~')
}

impl EntityRelationshipAttribute {
    /// Creates a new entity-relationship attribute without keys or comment.
    ///
    /// # Errors
    ///
    /// * [`NodeError::InvalidAttributeType`] if the Mermaid lexer would not
    ///   read `attribute_type` as one attribute word, for example because it
    ///   holds a space or is the key word `PK`, `FK` or `UK`.
    /// * [`NodeError::InvalidAttributeName`] if the same holds for `name`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use mermaid_builder::{NodeError, diagrams::entity_relationship::EntityRelationshipAttribute};
    ///
    /// # fn main() -> Result<(), NodeError> {
    /// let attribute = EntityRelationshipAttribute::new("varchar(255)", "username")?;
    /// assert_eq!(attribute.to_string(), "varchar(255) username");
    ///
    /// assert_eq!(
    ///     EntityRelationshipAttribute::new("double precision", "ratio"),
    ///     Err(NodeError::InvalidAttributeType("double precision".to_owned()))
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(
        attribute_type: impl Into<String>,
        name: impl Into<String>,
    ) -> Result<Self, NodeError> {
        let attribute_type = attribute_type.into();
        let name = name.into();
        if !is_attribute_word(&attribute_type) {
            return Err(NodeError::InvalidAttributeType(attribute_type));
        }
        if !is_attribute_word(&name) {
            return Err(NodeError::InvalidAttributeName(name));
        }
        Ok(Self { name, attribute_type, keys: BTreeSet::new(), comment: None })
    }

    /// Marks the attribute with `key`. Marking it twice with the same key has
    /// no further effect.
    #[must_use]
    pub fn with_key(mut self, key: EntityRelationshipKey) -> Self {
        self.keys.insert(key);
        self
    }

    /// Sets the comment of the attribute.
    ///
    /// # Errors
    ///
    /// * [`NodeError::InvalidAttributeComment`] if the Mermaid lexer would not
    ///   read `comment` between double quotes as one comment, because it holds
    ///   a double quote, or a tilde in its first whitespace-free run followed
    ///   by another tilde on the same line.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use mermaid_builder::{NodeError, diagrams::entity_relationship::EntityRelationshipAttribute};
    ///
    /// # fn main() -> Result<(), NodeError> {
    /// assert_eq!(
    ///     EntityRelationshipAttribute::new("int", "age")?.with_comment(r#"say "hi""#),
    ///     Err(NodeError::InvalidAttributeComment(r#"say "hi""#.to_owned()))
    /// );
    ///
    /// let attribute = EntityRelationshipAttribute::new("int", "age")?.with_comment("in years")?;
    /// assert_eq!(attribute.comment(), Some("in years"));
    /// assert_eq!(attribute.to_string(), r#"int age "in years""#);
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_comment(mut self, comment: impl Into<String>) -> Result<Self, NodeError> {
        let comment = comment.into();
        if !is_attribute_comment(&comment) {
            return Err(NodeError::InvalidAttributeComment(comment));
        }
        self.comment = Some(comment);
        Ok(self)
    }

    /// Returns the name of the attribute.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use mermaid_builder::{NodeError, diagrams::entity_relationship::EntityRelationshipAttribute};
    ///
    /// # fn main() -> Result<(), NodeError> {
    /// let attribute = EntityRelationshipAttribute::new("string", "username")?;
    /// assert_eq!(attribute.name(), "username");
    /// assert_eq!(attribute.to_string(), "string username");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the type of the attribute.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use mermaid_builder::{NodeError, diagrams::entity_relationship::EntityRelationshipAttribute};
    ///
    /// # fn main() -> Result<(), NodeError> {
    /// let attribute = EntityRelationshipAttribute::new("string", "username")?;
    /// assert_eq!(attribute.attribute_type(), "string");
    /// assert_eq!(attribute.to_string(), "string username");
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn attribute_type(&self) -> &str {
        &self.attribute_type
    }

    /// Returns the keys of the attribute, primary first, then foreign, then
    /// unique.
    pub fn keys(&self) -> impl Iterator<Item = EntityRelationshipKey> + '_ {
        self.keys.iter().copied()
    }

    /// Returns the comment of the attribute, if any.
    #[must_use]
    pub fn comment(&self) -> Option<&str> {
        self.comment.as_deref()
    }
}

impl Display for EntityRelationshipAttribute {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} {}", self.attribute_type, self.name)?;
        for (position, key) in self.keys.iter().enumerate() {
            f.write_str(if position == 0 { " " } else { ", " })?;
            write!(f, "{key}")?;
        }
        if let Some(comment) = &self.comment {
            write!(f, " \"{comment}\"")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use super::*;

    #[test]
    fn test_attribute_display_orders_keys_and_quotes_comment() -> Result<(), NodeError> {
        let attribute = EntityRelationshipAttribute::new("uuid", "organization_id")?
            .with_key(EntityRelationshipKey::UniqueKey)
            .with_key(EntityRelationshipKey::ForeignKey)
            .with_key(EntityRelationshipKey::PrimaryKey)
            .with_key(EntityRelationshipKey::ForeignKey)
            .with_comment("tenant ~scope~")?;
        assert_eq!(attribute.to_string(), r#"uuid organization_id PK, FK, UK "tenant ~scope~""#);
        assert_eq!(
            attribute.keys().collect::<alloc::vec::Vec<_>>(),
            [
                EntityRelationshipKey::PrimaryKey,
                EntityRelationshipKey::ForeignKey,
                EntityRelationshipKey::UniqueKey
            ]
        );
        assert_eq!(attribute.comment(), Some("tenant ~scope~"));
        assert_eq!(
            EntityRelationshipAttribute::new("int", "id")?
                .with_key(EntityRelationshipKey::UniqueKey)
                .to_string(),
            "int id UK"
        );
        assert_eq!(
            EntityRelationshipAttribute::new("int", "id")?.with_comment("")?.to_string(),
            r#"int id """#
        );
        Ok(())
    }

    #[test]
    fn test_attribute_words_follow_mermaid_lexer() {
        for word in [
            "int",
            "varchar(255)",
            "decimal(10,2)",
            "int[]",
            "*id",
            "_id",
            "x-y.z",
            "pkey",
            "pk_id",
            "FK2",
            "ukulele",
            "é",
            "名前",
            "µ",
            "x\u{2028}",
        ] {
            assert!(is_attribute_word(word), "{word} should be accepted");
        }
        for word in [
            "",
            "double precision",
            "1st",
            "-id",
            "a~b~",
            "a\"b",
            "a`b",
            "a?",
            "a:b",
            "\u{b4}",
            "\u{2028}x",
            "\u{3000}x",
            "pk",
            "PK",
            "Fk",
            "uk",
            "pk.id",
            "fk-id",
            "uk(1)",
            "pké",
        ] {
            assert!(!is_attribute_word(word), "{word} should be rejected");
        }
    }

    #[test]
    fn test_attribute_comments_follow_mermaid_lexer() {
        for comment in ["", "tenant", "a ~b~", "a~b", "a~b\n~", "a~b\u{2028}~", "multi\nline"] {
            assert!(is_attribute_comment(comment), "{comment:?} should be accepted");
        }
        for comment in ["\"", "say \"hi\"", "a~b~", "~a b~", "a~ ~", "a~b\u{a0}c~"] {
            assert!(!is_attribute_comment(comment), "{comment:?} should be rejected");
        }
    }

    #[test]
    fn test_attribute_constructors_reject_unreadable_text() -> Result<(), NodeError> {
        assert_eq!(
            EntityRelationshipAttribute::new("int", "pk"),
            Err(NodeError::InvalidAttributeName("pk".to_string()))
        );
        assert_eq!(
            EntityRelationshipAttribute::new("timestamp with time zone", "created_at"),
            Err(NodeError::InvalidAttributeType("timestamp with time zone".to_string()))
        );
        assert_eq!(
            EntityRelationshipAttribute::new("int", "id")?.with_comment("a~b~"),
            Err(NodeError::InvalidAttributeComment("a~b~".to_string()))
        );
        Ok(())
    }
}
