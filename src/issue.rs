use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize, de};

#[derive(Deserialize, Debug, Serialize)]
pub enum Label {
    #[serde(rename(deserialize = "not_bug"))]
    NotABug,
    #[serde(rename(deserialize = "info_requested"))]
    InfoRequested,
    #[serde(rename(deserialize = "acknowledged"))]
    Accepted,
    #[serde(rename(deserialize = "fixed"))]
    Fixed,
    #[serde(rename(deserialize = "duplicate"))]
    Duplicate,
    #[serde(rename(deserialize = "support"))]
    Support,
    #[serde(rename(deserialize = "suggestion"))]
    Suggestion,
}

#[derive(Deserialize, Debug, Serialize)]
pub enum Status {
    #[serde(rename(deserialize = "OPEN"))]
    Open,
    #[serde(rename(deserialize = "CLOSED"))]
    Closed,
}

#[derive(Debug, Serialize)]
pub struct Issue {
    pub id: String,

    pub title: String,
    pub description: String,
    pub labels: Vec<Label>,
    pub status: Status,

    created_at: DateTime<Utc>,
    last_affected_timestamp: DateTime<Utc>,
    affected_count: i64,
    views: i64,
    comment_count: i64,
    uri: String,
}

impl<'de> Deserialize<'de> for Issue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawAuthor {
            id: String,
            nick: String,
        }

        #[derive(Deserialize)]
        struct RawViewer {
            #[serde(rename(deserialize = "isAffected"))]
            is_affected: bool,
            #[serde(rename(deserialize = "isSubscribed"))]
            is_subscribed: bool,
            #[serde(rename(deserialize = "hasUnreadUpdates"))]
            has_unread_updates: bool,
        }

        #[derive(Deserialize)]
        struct RawFields {
            version: Vec<String>,
            category: Vec<String>,
            platform: Vec<String>,
            screenshots_mandatory: Vec<String>,
        }

        #[derive(Deserialize)]
        struct RawData {
            pub id: String,
            author_id: String,
            project_id: String,
            created_at: i64,
            last_affected_ts: i64,
            state: Status,
            language: String,
            description: String,
            fields: RawFields,
            labels: Vec<Label>,
            users_affected_count: i64,
            users_viewed_count: i64,
            comments_count: i64,
            project_name: String,
            #[serde(rename(deserialize = "detectedLang"))]
            detected_lang: String,
            #[serde(rename(deserialize = "hasUnshownPrivateFields"))]
            has_unshown_private_fields: bool,
            author: RawAuthor,
            viewer: RawViewer,
            uri: String,
        }

        #[derive(Deserialize)]
        struct RawIssue {
            pub status: String,
            pub data: RawData,
        }

        let raw = RawIssue::deserialize(deserializer)?;
        let mut parts = raw.data.description.splitn(2, '\n');

        let title = parts
            .next()
            .ok_or_else(|| de::Error::custom("no title found"))?
            .to_string();

        let description = parts
            .next()
            .ok_or_else(|| de::Error::custom("no description found"))?
            .to_string();

        Ok(Issue {
            id: raw.data.id,
            title,
            description,
            labels: raw.data.labels,
            status: raw.data.state,

            created_at: DateTime::<Utc>::from_timestamp_secs(raw.data.created_at)
                .ok_or(de::Error::custom("invalid creation timestamp"))?,
            last_affected_timestamp: DateTime::<Utc>::from_timestamp_secs(
                raw.data.last_affected_ts,
            )
            .ok_or(de::Error::custom("invalid last_affected timestamp"))?,
            affected_count: raw.data.users_affected_count,
            views: raw.data.users_viewed_count,
            comment_count: raw.data.comments_count,
            uri: raw.data.uri,
        })
    }
}

#[cfg(test)]
#[test]
fn test_issue_serde() -> std::io::Result<()> {
    use std::fs;

    let data: String = fs::read_to_string("./tests/issue.json")?;
    let issue = serde_json::from_str::<Issue>(&data)?;
    println!("{}", serde_json::to_string_pretty(&issue)?);
    Ok(())
}
