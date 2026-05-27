use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool, query_scalar};
use uuid::Uuid;

use crate::{app_error::AppError, models::role::Role};

#[derive(Serialize, Deserialize)]
pub struct AddMemberRequest {
    pub chat_id: Uuid,
    pub user_id: Uuid,
    pub role: Role,
}

pub struct ChatMember {
    pub chat_id: Uuid,
    pub user_id: Uuid,
    pub role: Role,
    pub joined_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct ChatParticipantProfile {
    pub user_id: Uuid,
    pub name: String,
    pub profile_picture: Option<String>,
    pub joined_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct InboxChat {
    pub chat_id: Uuid,
    pub is_group: bool,
    pub group_name: Option<String>,
    pub other_user_name: Option<String>,
    pub other_user_picture: Option<String>,
    pub last_sender_name: Option<String>,
    pub last_sender_id: Option<Uuid>,
    pub last_message: String,
    pub last_message_at: Option<DateTime<Utc>>,
    pub unread_count: i64,
}

impl ChatMember {
    pub async fn add_initial(
        request: AddMemberRequest,
        conn: &mut PgConnection,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
        INSERT INTO chat_members (chat_id, user_id, role) 
        VALUES ($1, $2, $3) ON CONFLICT (chat_id, user_id)
        DO UPDATE SET role = EXCLUDED.role"#,
            request.chat_id,
            request.user_id,
            request.role as Role
        )
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn add(
        request: AddMemberRequest,
        current_user_id: Uuid,
        conn: &mut PgConnection,
    ) -> Result<(), AppError> {
        let current_user_role = query_scalar!(
            r#"SELECT role as "role: Role" FROM chat_members WHERE chat_id = $1 AND user_id = $2"#,
            request.chat_id,
            current_user_id
        )
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AppError::Unauthorized)?;

        if current_user_role != Role::Admin && current_user_role != Role::Moderator {
            return Err(AppError::Unauthorized);
        }

        if request.role == Role::Admin {
            return Err(AppError::Unauthorized);
        }

        sqlx::query!(
            r#"INSERT INTO chat_members (chat_id, user_id, role)
            VALUES ($1, $2, $3) ON CONFLICT (chat_id, user_id)
            DO UPDATE SET role = EXCLUDED.role
            "#,
            request.chat_id,
            request.user_id,
            request.role as Role
        )
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn exit_group(chat_id: Uuid, user_id: Uuid, pool: &PgPool) -> Result<(), AppError> {
        sqlx::query!(
            r#"DELETE FROM chat_members WHERE chat_id = $1 AND user_id = $2"#,
            chat_id,
            user_id
        )
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn remove_from_group(
        chat_id: Uuid,
        target_id: Uuid,
        current_user: Uuid,
        pool: &PgPool,
    ) -> Result<(), AppError> {
        let current_user_role = sqlx::query_scalar!(
            r#"SELECT role as "role: Role" from chat_members WHERE chat_id = $1 AND user_id = $2"#,
            chat_id,
            current_user
        )
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::Unauthorized)?;

        if current_user_role != Role::Admin && current_user_role != Role::Moderator {
            return Err(AppError::Unauthorized);
        }

        let target_user_exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM chat_members WHERE chat_id = $1 AND user_id = $2) as "exists!""#,
            chat_id,
            target_id
        )
        .fetch_one(pool)
        .await?;

        if !target_user_exists {
            return Err(AppError::UserNotFound);
        }

        sqlx::query!(
            r#"DELETE FROM chat_members 
            WHERE chat_id = $1 AND user_id = $2"#,
            chat_id,
            target_id,
        )
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn fetch_participants(
        chat_id: Uuid,
        current_user: Uuid,
        pool: &PgPool,
    ) -> Result<Vec<ChatParticipantProfile>, AppError> {
        let is_member = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM chat_members WHERE chat_id = $1 AND user_id = $2) as "exists!""#, chat_id, current_user
        ).fetch_one(pool).await?;

        if !is_member {
            return Err(AppError::Unauthorized);
        }

        sqlx::query_as!(
            ChatParticipantProfile,
            r#"
        SELECT u.id as user_id, u.name, u.profile_picture, m.joined_at 
        FROM chat_members m 
        JOIN users u ON m.user_id = u.id
        WHERE m.chat_id = $1
        ORDER BY m.joined_at ASC"#,
            chat_id
        )
        .fetch_all(pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn fetch_user_inbox(
        user_id: Uuid,
        pool: &PgPool,
    ) -> Result<Vec<InboxChat>, AppError> {
        sqlx::query_as!(
            InboxChat,
            r#"
        SELECT 
            c.id as chat_id,
            c.is_group,
            c.group_name,
            (SELECT u.profile_picture
             FROM chat_members cm2
             JOIN users u ON u.id = cm2.user_id
             WHERE cm2.chat_id = c.id AND cm2.user_id != $1 AND NOT c.is_group
             LIMIT 1) as other_user_picture,
            (SELECT COALESCE(con.saved_name, u.name)
             FROM chat_members cm2
             JOIN users u ON u.id = cm2.user_id
             LEFT JOIN contacts con ON con.contact_id = cm2.user_id AND con.user_id = $1
             WHERE cm2.chat_id = c.id AND cm2.user_id != $1 AND NOT c.is_group
             LIMIT 1) as other_user_name,
            (SELECT m.sender_id
             FROM messages m
             WHERE m.chat_id = c.id
             ORDER BY m.created_at DESC
             LIMIT 1) as last_sender_id,
            (SELECT 
                CASE 
                    WHEN m.sender_id = $1 THEN 'Me'
                    ELSE COALESCE(con.saved_name, u.name)
                END
             FROM messages m
             JOIN users u ON u.id = m.sender_id
             LEFT JOIN contacts con ON con.contact_id = m.sender_id AND con.user_id = $1
             WHERE m.chat_id = c.id
             ORDER BY m.created_at DESC
             LIMIT 1) as last_sender_name,
            COALESCE((
                SELECT CASE
                    WHEN content != '' THEN content
                    WHEN message_type = 'image' THEN 'Photo'
                    WHEN message_type = 'video' THEN 'Video'
                    ELSE ''
                END
                FROM messages
                WHERE chat_id = c.id
                ORDER BY created_at DESC
                LIMIT 1
            ), '') as "last_message!",
            (SELECT created_at FROM messages
             WHERE chat_id = c.id
             ORDER BY created_at DESC
             LIMIT 1) as last_message_at,
            COALESCE((
                SELECT COUNT(*) FROM messages m
                WHERE m.chat_id = c.id
                AND m.sender_id != $1
                AND NOT EXISTS (
                    SELECT 1 FROM message_receipts mr
                    WHERE mr.message_id = m.id
                    AND mr.user_id = $1
                    AND mr.status = 'read'
                )
            ), 0) as "unread_count!"
        FROM chats c
        JOIN chat_members cm ON c.id = cm.chat_id
        WHERE cm.user_id = $1
        ORDER BY last_message_at DESC NULLS LAST"#,
            user_id
        )
        .fetch_all(pool)
        .await
        .map_err(AppError::from)
    }
}
