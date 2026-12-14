//! CLI argument definitions using clap derive macros

use crate::output::OutputFormat;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Intelliflo CRM CLI - optimized for AI agent usage
///
/// An unofficial command-line interface for the Intelliflo Platform API.
/// All commands output structured JSON by default for easy parsing by AI agents.
#[derive(Parser)]
#[command(name = "intelliflo")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Output format (json or table) [default: json, or `default_format` from config]
    #[arg(long, global = true, env = "INTELLIFLO_FORMAT")]
    pub format: Option<OutputFormat>,

    /// Configuration profile to use
    #[arg(long, global = true, env = "INTELLIFLO_PROFILE")]
    pub profile: Option<String>,

    /// API region (uk or us)
    #[arg(
        long,
        global = true,
        env = "INTELLIFLO_REGION",
        ignore_case = true,
        value_parser = ["uk", "gb", "us"]
    )]
    pub region: Option<String>,

    /// Enable verbose (debug) logging on stderr; secrets are never logged
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Print the request a mutating command would send (secrets redacted) instead of sending it
    #[arg(long, global = true, env = "INTELLIFLO_DRY_RUN")]
    pub dry_run: bool,

    /// Request timeout in seconds
    #[arg(long, global = true, env = "INTELLIFLO_TIMEOUT", default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..))]
    pub timeout: u64,

    /// Retries for transient failures (429, 502/503/504, connection errors); 0 disables
    #[arg(
        long,
        global = true,
        env = "INTELLIFLO_MAX_RETRIES",
        default_value_t = 3
    )]
    pub max_retries: u32,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Manage CRM clients and their sub-resources
    Clients(ClientsCommand),

    /// Manage sales leads
    Leads(LeadsCommand),

    /// View adviser information
    Advisers(AdvisersCommand),

    /// Manage financial plans and their sub-resources
    Plans(PlansCommand),

    /// Manage client assets and valuations
    Assets(AssetsCommand),

    /// Manage funds, sectors, and providers
    Funds(FundsCommand),

    /// Manage opportunities, campaigns, and propositions
    Opportunities(OpportunitiesCommand),

    /// Manage service cases
    #[command(name = "servicecases")]
    ServiceCases(ServiceCasesCommand),

    /// Manage product quotes
    Quotes(QuotesCommand),

    /// Manage documents
    Documents(DocumentsCommand),

    /// Manage client and plan fees
    Fees(FeesCommand),

    /// Manage webhook subscriptions
    Webhooks(WebhooksCommand),

    /// View tenant information
    Tenants(TenantsCommand),

    /// Manage CLI configuration
    Config(ConfigCommand),

    /// Generate a shell completion script (bash, zsh, fish, elvish, powershell)
    Completions {
        /// Target shell
        shell: clap_complete::Shell,
    },
}

// ============================================================================
// Shared option structs
// ============================================================================

/// Options for listing resources
#[derive(Parser, Debug)]
pub struct ListOptions {
    /// OData filter expression (e.g., "person.firstName eq 'John'")
    #[arg(long, short)]
    pub filter: Option<String>,

    /// Number of results per page (max 100)
    #[arg(long, default_value = "25", value_parser = clap::value_parser!(u32).range(1..=100))]
    pub top: u32,

    /// Number of results to skip (for pagination)
    #[arg(long, default_value = "0")]
    pub skip: u32,

    /// Order by field (e.g., "id desc", "createdAt asc")
    #[arg(long)]
    pub order_by: Option<String>,

    /// Fetch every page (pages of --top items, starting at --skip)
    #[arg(long, conflicts_with = "limit")]
    pub all: bool,

    /// Fetch pages until this many items have been returned
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub limit: Option<u32>,
}

/// Options for creating/updating with data
#[derive(Parser, Debug)]
pub struct DataOptions {
    /// JSON data for the entity
    #[arg(long, conflicts_with_all = ["file", "stdin"])]
    pub data: Option<String>,

    /// Read data from JSON file
    #[arg(long, conflicts_with_all = ["data", "stdin"])]
    pub file: Option<PathBuf>,

    /// Read data from stdin
    #[arg(long, conflicts_with_all = ["data", "file"])]
    pub stdin: bool,
}

// ============================================================================
// Clients command
// ============================================================================

#[derive(Parser)]
pub struct ClientsCommand {
    #[command(subcommand)]
    pub action: ClientsAction,
}

#[derive(Subcommand)]
pub enum ClientsAction {
    /// List clients with optional filtering
    List(ListOptions),

    /// Get a client by ID
    Get {
        /// Client ID
        id: i64,
    },

    /// Check if a client exists
    Exists {
        /// Client ID
        id: i64,
    },

    /// Create a new client
    Create(DataOptions),

    /// Update a client
    Update {
        /// Client ID
        id: i64,
        #[command(flatten)]
        data: DataOptions,
        /// Use PATCH instead of PUT (partial update)
        #[arg(long)]
        patch: bool,
    },

    /// Delete a client
    Delete {
        /// Client ID
        id: i64,
        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// List client segments
    Segments,

    /// Manage client addresses
    Addresses(ClientAddressesCommand),

    /// Manage client contact details
    Contacts(ClientContactsCommand),

    /// Manage client dependants
    Dependants(ClientDependantsCommand),

    /// Manage client employments
    Employments(ClientEmploymentsCommand),

    /// Manage client incomes
    Incomes(ClientIncomesCommand),

    /// Manage client expenditures
    Expenditures(ClientExpendituresCommand),

    /// Manage client vulnerabilities
    Vulnerabilities(ClientVulnerabilitiesCommand),

    /// Manage client marketing preferences
    MarketingPreferences(ClientMarketingPreferencesCommand),

    /// Manage client relationships
    Relationships(ClientRelationshipsCommand),
}

// Client sub-resource commands
#[derive(Parser)]
pub struct ClientAddressesCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientContactsCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientDependantsCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientEmploymentsCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientIncomesCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientExpendituresCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientVulnerabilitiesCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientMarketingPreferencesCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Parser)]
pub struct ClientRelationshipsCommand {
    #[command(subcommand)]
    pub action: ClientSubResourceAction,
}

#[derive(Subcommand)]
pub enum ClientSubResourceAction {
    /// List sub-resources for a client
    List {
        /// Client ID
        client_id: i64,
    },
    /// Get a specific sub-resource
    Get {
        /// Client ID
        client_id: i64,
        /// Resource ID
        id: i64,
    },
    /// Create a sub-resource
    Create {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },
    /// Update a sub-resource
    Update {
        /// Client ID
        client_id: i64,
        /// Resource ID
        id: i64,
        #[command(flatten)]
        data: DataOptions,
    },
    /// Delete a sub-resource
    Delete {
        /// Client ID
        client_id: i64,
        /// Resource ID
        id: i64,
    },
}

// ============================================================================
// Leads command
// ============================================================================

#[derive(Parser)]
pub struct LeadsCommand {
    #[command(subcommand)]
    pub action: LeadsAction,
}

#[derive(Subcommand)]
pub enum LeadsAction {
    /// List leads with optional filtering
    List(ListOptions),

    /// Get a lead by ID
    Get {
        /// Lead ID
        id: i64,
    },

    /// Check if a lead exists
    Exists {
        /// Lead ID
        id: i64,
    },

    /// Create a new lead
    Create(DataOptions),

    /// Update a lead
    Update {
        /// Lead ID
        id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Delete a lead
    Delete {
        /// Lead ID
        id: i64,
        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// List lead opportunities
    Opportunities {
        /// Lead ID
        lead_id: i64,
    },
}

// ============================================================================
// Advisers command
// ============================================================================

#[derive(Parser)]
pub struct AdvisersCommand {
    #[command(subcommand)]
    pub action: AdvisersAction,
}

#[derive(Subcommand)]
pub enum AdvisersAction {
    /// List advisers with optional filtering
    List(ListOptions),

    /// Get an adviser by ID
    Get {
        /// Adviser ID
        id: i64,
    },

    /// Check if an adviser exists
    Exists {
        /// Adviser ID
        id: i64,
    },
}

// ============================================================================
// Plans command
// ============================================================================

#[derive(Parser)]
pub struct PlansCommand {
    #[command(subcommand)]
    pub action: PlansAction,
}

#[derive(Subcommand)]
pub enum PlansAction {
    /// List plans for a client
    List {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get a plan by ID
    Get {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// Check if a plan exists
    Exists {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// Create a plan for a client
    Create {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Update a plan
    Update {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
        #[command(flatten)]
        data: DataOptions,
        /// Use PATCH instead of PUT
        #[arg(long)]
        patch: bool,
    },

    /// Delete a plan
    Delete {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// List plan holdings
    Holdings {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan contributions
    Contributions {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan withdrawals
    Withdrawals {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan valuations
    Valuations {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan beneficiaries
    Beneficiaries {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan charges
    Charges {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan transactions
    Transactions {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// List plan fees
    Fees {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },
}

// ============================================================================
// Assets command
// ============================================================================

#[derive(Parser)]
pub struct AssetsCommand {
    #[command(subcommand)]
    pub action: AssetsAction,
}

#[derive(Subcommand)]
pub enum AssetsAction {
    /// List assets for a client
    List {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get an asset by ID
    Get {
        /// Client ID
        client_id: i64,
        /// Asset ID
        asset_id: i64,
    },

    /// Create an asset
    Create {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Update an asset
    Update {
        /// Client ID
        client_id: i64,
        /// Asset ID
        asset_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Delete an asset
    Delete {
        /// Client ID
        client_id: i64,
        /// Asset ID
        asset_id: i64,
    },

    /// List asset valuations
    Valuations {
        /// Client ID
        client_id: i64,
        /// Asset ID
        asset_id: i64,
    },
}

// ============================================================================
// Funds command
// ============================================================================

#[derive(Parser)]
pub struct FundsCommand {
    #[command(subcommand)]
    pub action: FundsAction,
}

#[derive(Subcommand)]
pub enum FundsAction {
    /// List funds
    List(ListOptions),

    /// Get a fund by ID
    Get {
        /// Fund ID
        id: i64,
    },

    /// Create a fund (non-feed only)
    Create(DataOptions),

    /// Update a fund (non-feed only)
    Update {
        /// Fund ID
        id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// List fund sectors
    Sectors,

    /// List fund providers
    Providers,

    /// List product providers
    ProductProviders(ListOptions),
}

// ============================================================================
// Opportunities command
// ============================================================================

#[derive(Parser)]
pub struct OpportunitiesCommand {
    #[command(subcommand)]
    pub action: OpportunitiesAction,
}

#[derive(Subcommand)]
pub enum OpportunitiesAction {
    /// List opportunities for a client
    ListClient {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// List opportunities for a lead
    ListLead {
        /// Lead ID
        lead_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get a client opportunity
    GetClient {
        /// Client ID
        client_id: i64,
        /// Opportunity ID
        opportunity_id: i64,
    },

    /// Create an opportunity for a client
    CreateClient {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// List opportunity types
    Types,

    /// List opportunity statuses
    Statuses,

    /// List campaigns
    Campaigns,

    /// List campaign types
    CampaignTypes,

    /// List campaign channels
    CampaignChannels,

    /// List propositions
    Propositions,
}

// ============================================================================
// Service Cases command
// ============================================================================

#[derive(Parser)]
pub struct ServiceCasesCommand {
    #[command(subcommand)]
    pub action: ServiceCasesAction,
}

#[derive(Subcommand)]
pub enum ServiceCasesAction {
    /// List service cases for a client
    List {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get a service case
    Get {
        /// Client ID
        client_id: i64,
        /// Service case ID
        case_id: i64,
    },

    /// Create a service case
    Create {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Update a service case
    Update {
        /// Client ID
        client_id: i64,
        /// Service case ID
        case_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },
}

// ============================================================================
// Quotes command
// ============================================================================

#[derive(Parser)]
pub struct QuotesCommand {
    #[command(subcommand)]
    pub action: QuotesAction,
}

#[derive(Subcommand)]
pub enum QuotesAction {
    /// List quotes for a client
    List {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get a quote
    Get {
        /// Client ID
        client_id: i64,
        /// Quote ID
        quote_id: i64,
    },

    /// Create a quote
    Create {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Set quote status
    SetStatus {
        /// Client ID
        client_id: i64,
        /// Quote ID
        quote_id: i64,
        /// New status
        status: String,
    },

    /// List quote results
    Results {
        /// Client ID
        client_id: i64,
        /// Quote ID
        quote_id: i64,
    },

    /// Get quote result benefits
    Benefits {
        /// Client ID
        client_id: i64,
        /// Quote ID
        quote_id: i64,
        /// Result ID
        result_id: i64,
    },
}

// ============================================================================
// Documents command
// ============================================================================

#[derive(Parser)]
pub struct DocumentsCommand {
    #[command(subcommand)]
    pub action: DocumentsAction,
}

#[derive(Subcommand)]
pub enum DocumentsAction {
    /// List documents for a client
    List {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get a document
    Get {
        /// Client ID
        client_id: i64,
        /// Document ID
        document_id: i64,
    },

    /// Update document metadata
    Update {
        /// Client ID
        client_id: i64,
        /// Document ID
        document_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// List document folders
    Folders,
}

// ============================================================================
// Fees command
// ============================================================================

#[derive(Parser)]
pub struct FeesCommand {
    #[command(subcommand)]
    pub action: FeesAction,
}

#[derive(Subcommand)]
pub enum FeesAction {
    /// List fees for a client
    ListClient {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        options: ListOptions,
    },

    /// Get a client fee
    GetClient {
        /// Client ID
        client_id: i64,
        /// Fee ID
        fee_id: i64,
    },

    /// Create a fee for a client
    CreateClient {
        /// Client ID
        client_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// Update a client fee
    UpdateClient {
        /// Client ID
        client_id: i64,
        /// Fee ID
        fee_id: i64,
        #[command(flatten)]
        data: DataOptions,
    },

    /// List fees for a plan
    ListPlan {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
    },

    /// Link a fee to a plan
    LinkPlan {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
        /// Fee ID
        fee_id: i64,
    },

    /// Unlink a fee from a plan
    UnlinkPlan {
        /// Client ID
        client_id: i64,
        /// Plan ID
        plan_id: i64,
        /// Fee ID
        fee_id: i64,
    },
}

// ============================================================================
// Webhooks command
// ============================================================================

#[derive(Parser)]
pub struct WebhooksCommand {
    #[command(subcommand)]
    pub action: WebhooksAction,
}

#[derive(Subcommand)]
pub enum WebhooksAction {
    /// List webhook subscriptions
    List,

    /// Get a webhook subscription
    Get {
        /// Webhook ID
        id: i64,
    },

    /// Create a webhook subscription
    Create(DataOptions),

    /// Delete a webhook subscription
    Delete {
        /// Webhook ID
        id: i64,
    },
}

// ============================================================================
// Tenants command
// ============================================================================

#[derive(Parser)]
pub struct TenantsCommand {
    #[command(subcommand)]
    pub action: TenantsAction,
}

#[derive(Subcommand)]
pub enum TenantsAction {
    /// Get the current tenant
    Current,

    /// Get a tenant by ID
    Get {
        /// Tenant ID
        id: i64,
    },
}

// ============================================================================
// Config command
// ============================================================================

#[derive(Parser)]
pub struct ConfigCommand {
    #[command(subcommand)]
    pub action: ConfigAction,
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key (e.g., "default_profile", "default_region")
        key: String,
        /// Value to set
        value: String,
    },

    /// Manage profiles
    Profile(ProfileCommand),

    /// Authentication commands
    Auth(AuthCommand),
}

#[derive(Parser)]
pub struct ProfileCommand {
    #[command(subcommand)]
    pub action: ProfileAction,
}

#[derive(Subcommand)]
pub enum ProfileAction {
    /// List all profiles
    List,

    /// Create a new profile
    Create {
        /// Profile name
        name: String,
        /// Client ID
        #[arg(long)]
        client_id: String,
        /// API region (uk or us)
        #[arg(long, default_value = "uk")]
        region: String,
        /// Tenant ID (optional)
        #[arg(long)]
        tenant_id: Option<String>,
    },

    /// Delete a profile
    Delete {
        /// Profile name
        name: String,
    },

    /// Set the default profile
    Use {
        /// Profile name
        name: String,
    },
}

#[derive(Parser)]
pub struct AuthCommand {
    #[command(subcommand)]
    pub action: AuthAction,
}

#[derive(Subcommand)]
pub enum AuthAction {
    /// Set credentials for a profile
    Login {
        /// Profile name (uses default if not specified)
        #[arg(long)]
        profile: Option<String>,

        /// Client secret
        #[arg(long)]
        client_secret: String,

        /// API key
        #[arg(long)]
        api_key: String,
    },

    /// Clear credentials for a profile
    Logout {
        /// Profile name (uses default if not specified)
        #[arg(long)]
        profile: Option<String>,
    },

    /// Check authentication status (environment variables and/or a profile)
    Status {
        /// Profile name (uses default if not specified)
        #[arg(long)]
        profile: Option<String>,

        /// Also request an access token to verify the credentials (network call)
        #[arg(long)]
        check: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn list_options_parse() {
        let cli = Cli::try_parse_from([
            "intelliflo",
            "clients",
            "list",
            "--top",
            "50",
            "--skip",
            "10",
            "--all",
            "-f",
            "x eq 1",
        ])
        .unwrap();
        let Commands::Clients(ClientsCommand {
            action: ClientsAction::List(opts),
        }) = cli.command
        else {
            panic!("wrong command");
        };
        assert_eq!((opts.top, opts.skip, opts.all), (50, 10, true));
        assert_eq!(opts.filter.as_deref(), Some("x eq 1"));
    }

    #[test]
    fn invalid_values_are_usage_errors() {
        for args in [
            vec!["intelliflo", "clients", "list", "--top", "0"],
            vec!["intelliflo", "clients", "list", "--top", "101"],
            vec!["intelliflo", "clients", "list", "--all", "--limit", "5"],
            vec!["intelliflo", "--region", "eu", "clients", "list"],
            vec!["intelliflo", "clients", "get", "abc"],
        ] {
            assert!(Cli::try_parse_from(&args).is_err(), "{args:?} should fail");
        }
    }

    #[test]
    fn global_flags_parse_anywhere() {
        let cli = Cli::try_parse_from([
            "intelliflo",
            "clients",
            "delete",
            "1",
            "--dry-run",
            "--region",
            "US",
            "--format",
            "table",
        ])
        .unwrap();
        assert!(cli.dry_run);
        // Case-insensitive; main() lowercases before use.
        assert!(cli.region.unwrap().eq_ignore_ascii_case("us"));
        assert!(matches!(cli.format, Some(OutputFormat::Table)));
    }
}
