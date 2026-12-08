//! `anima code bot sign-ins` and `remove-sign-in`: the copies of the sign-ins of agent programs
//! that the hub keeps for its bots (THR-264, task TH204). Only the person in the Anima app or a
//! browser may read or remove them (R-NEW-codev6i): the commands send nothing and say so. No MCP
//! tool, as they name the place of a secret (MCP-004).

#[derive(Debug, clap::Args)]
pub struct SignInsArgs {
    /// Not used: the command only says where to see the copies.
    #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
    _given: Vec<String>,
}

#[derive(Debug, clap::Args)]
pub struct RemoveSignInArgs {
    /// Not used: the command only says where to remove a copy.
    #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
    _given: Vec<String>,
}
