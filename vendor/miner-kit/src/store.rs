// ! What the kit keeps in the app's own database, through the app's store.

pub type StoreError = Box<dyn std::error::Error + Send + Sync>;

pub trait Settings: Send + Sync + 'static {
    fn setting(&self, key: &str) -> Result<Option<String>, StoreError>;

    fn set_setting(&self, key: &str, value: &str) -> Result<(), StoreError>;

    fn delete_setting(&self, key: &str) -> Result<(), StoreError>;
}
