//! The shortest way to the values of a form (CVM-036): the exact page, the exact rights and, where
//! the provider has a shell, one command that makes the credentials with those rights only.
//! Each command prints what [`super::pasted`] reads. Read from the documents of the providers on
//! 2026-12-31.

/// The way of one provider, or of one of its regions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    /// The value of a field with choices that this way is for; none for each value.
    pub choice: Option<&'static str>,
    /// None for a server of the person, whose address Anima does not know.
    pub page: Option<&'static str>,
    pub steps: &'static [&'static str],
    /// The names of the rights, as the provider writes them.
    pub rights: &'static [&'static str],
    /// For the shell of the provider. It holds no secret.
    pub command: Option<&'static str>,
}

impl Setup {
    const fn page(page: &'static str, steps: &'static [&'static str]) -> Self {
        Self {
            choice: None,
            page: Some(page),
            steps,
            rights: &[],
            command: None,
        }
    }

    const fn rights(mut self, rights: &'static [&'static str]) -> Self {
        self.rights = rights;
        self
    }

    const fn command(mut self, command: &'static str) -> Self {
        self.command = Some(command);
        self
    }
}

pub const HETZNER: &[Setup] = &[Setup::page(
    "https://console.hetzner.com/projects",
    &[
        "Open your project, then Security, API tokens and Generate API token.",
        "Select Read & Write, and copy the token.",
    ],
)
.rights(&["Read & Write"])];

pub const DIGITALOCEAN: &[Setup] = &[Setup::page(
    "https://cloud.digitalocean.com/account/api/tokens",
    &[
        "Select Generate New Token, then Custom Scopes, and the scopes below.",
        "Copy the token. DigitalOcean shows it one time.",
    ],
)
.rights(&[
    "droplet:read",
    "droplet:create",
    "droplet:delete",
    "regions:read",
    "sizes:read",
    "actions:read",
    "image:read",
    "snapshot:read",
    "vpc:read",
    "ssh_key:read",
])];

pub const VULTR: &[Setup] = &[Setup::page(
    "https://console.vultr.com",
    &[
        "Select your user name, then Manage User, API Access and Create API Key. Copy the key.",
        "If the Access Control List there limits the addresses, add the address of your hub.",
    ],
)];

const OVH_STEPS: &[&str] = &[
    "Sign in. The rights are filled in. Give any name, and set the validity to Unlimited.",
    "Create the keys, then select and copy all three.",
];
const OVH_RIGHTS: &[&str] = &[
    "GET /me",
    "GET /cloud/project",
    "GET /cloud/project/*",
    "POST /cloud/project/*",
    "DELETE /cloud/project/*",
];

const fn ovh(region: &'static str, page: &'static str) -> Setup {
    Setup {
        choice: Some(region),
        ..Setup::page(page, OVH_STEPS).rights(OVH_RIGHTS)
    }
}

pub const OVHCLOUD: &[Setup] = &[
    ovh(
        "ovh-eu",
        "https://auth.eu.ovhcloud.com/api/createToken?GET=/me&GET=/cloud/project&GET=/cloud/project/*&POST=/cloud/project/*&DELETE=/cloud/project/*",
    ),
    ovh(
        "ovh-ca",
        "https://auth.ca.ovhcloud.com/api/createToken?GET=/me&GET=/cloud/project&GET=/cloud/project/*&POST=/cloud/project/*&DELETE=/cloud/project/*",
    ),
    ovh(
        "ovh-us",
        "https://auth.us.ovhcloud.com/api/createToken?GET=/me&GET=/cloud/project&GET=/cloud/project/*&POST=/cloud/project/*&DELETE=/cloud/project/*",
    ),
];

pub const AWS: &[Setup] = &[Setup::page(
    "https://console.aws.amazon.com/",
    &[
        "Sign in, and open CloudShell with its icon in the top bar.",
        "Run the command. It makes a user with only the rights below, and prints its access key.",
    ],
)
.rights(&[
    "ec2:DescribeInstances",
    "ec2:DescribeInstanceTypes",
    "ec2:DescribeImages",
    "ec2:DescribeKeyPairs",
    "ec2:RunInstances",
    "ec2:CreateTags",
    "ec2:TerminateInstances",
    "pricing:GetProducts",
])
.command(concat!(
    "N=anima-hub-$RANDOM; aws iam create-user --user-name $N > /dev/null && ",
    "aws iam put-user-policy --user-name $N --policy-name anima-servers --policy-document ",
    r#"'{"Version":"2012-10-17","Statement":[{"Effect":"Allow","Resource":"*","Action":["#,
    r#""ec2:DescribeInstances","ec2:DescribeInstanceTypes","ec2:DescribeImages","ec2:DescribeKeyPairs","#,
    r#""ec2:RunInstances","ec2:CreateTags","ec2:TerminateInstances","pricing:GetProducts"]}]}' && "#,
    "aws iam create-access-key --user-name $N --query 'AccessKey.[AccessKeyId,SecretAccessKey]' --output text",
))];

pub const AZURE: &[Setup] = &[Setup::page(
    "https://shell.azure.com",
    &[
        "Sign in and select Bash. No storage is necessary.",
        "Run the command. It makes an application with the role below on your subscription, and prints its secret, which works for one year.",
    ],
)
.rights(&["Contributor"])
.command(concat!(
    "S=$(az account show --query id -o tsv) && ",
    "az provider register -n Microsoft.Compute && az provider register -n Microsoft.Network && ",
    "az ad sp create-for-rbac --name anima-hub-$RANDOM$RANDOM --role Contributor --scopes /subscriptions/$S --years 1 ",
    r#"--query "{appId:appId,password:password,tenant:tenant,subscription:'$S'}" -o json"#,
))];

pub const GOOGLE: &[Setup] = &[Setup::page(
    "https://console.cloud.google.com/?cloudshell=true",
    &[
        "Select your project at the top. Cloud Shell opens at the bottom.",
        "Run the command. It makes a service account with the role below, and prints its key.",
        "A new organization blocks such keys until an administrator permits them.",
    ],
)
.rights(&["Compute Instance Admin (v1)"])
.command(concat!(
    "P=$(gcloud config get-value project) && N=anima-hub-$RANDOM && M=$N@$P.iam.gserviceaccount.com && ",
    "gcloud services enable compute.googleapis.com cloudbilling.googleapis.com && ",
    "gcloud iam service-accounts create $N && sleep 10 && ",
    "gcloud projects add-iam-policy-binding $P --member=serviceAccount:$M ",
    "--role=roles/compute.instanceAdmin.v1 --condition=None > /dev/null && ",
    "gcloud iam service-accounts keys create $N.json --iam-account=$M && cat $N.json && rm $N.json",
))];

pub const PROXMOX: &[Setup] = &[Setup {
    choice: None,
    page: None,
    steps: &[
        "In Proxmox, select a node and open its Shell as root.",
        "Run the command. It makes a user with only the roles below, and prints its token, the address and the fingerprint of the certificate.",
    ],
    rights: &["PVEVMAdmin", "PVEDatastoreUser", "PVESDNUser"],
    command: Some(concat!(
        "U=anima$RANDOM@pve; pveum user add $U && ",
        "pveum acl modify / --users $U --roles PVEVMAdmin,PVEDatastoreUser,PVESDNUser && ",
        "pveum user token add $U hub --privsep 0 --output-format json && echo && ",
        "echo https://$(hostname -I | cut -d' ' -f1):8006 && ",
        "{ [ -f /etc/pve/local/pveproxy-ssl.pem ] || ",
        "openssl x509 -in /etc/pve/local/pve-ssl.pem -noout -fingerprint -sha256; }",
    )),
}];
