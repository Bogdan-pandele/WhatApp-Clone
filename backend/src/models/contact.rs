use uuid::Uuid;

pub struct Contact {
    pub user_id: Uuid,
    pub contact_id: Uuid,
    pub saved_name: String,
}
