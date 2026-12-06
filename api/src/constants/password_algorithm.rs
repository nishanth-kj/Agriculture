use crate::define_code_value_enum;

define_code_value_enum! {
    /// Password hashing algorithm code and value pairs (`PASSWORD_HASH_ALGORITHM`)
    pub enum PasswordAlgorithm(i32, &'static str) {
        ARGON2ID(1, "Argon2id"),
        BCRYPT(2, "Bcrypt"),
    }
}
