use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub check: String,
    pub output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpsReport {
    pub summary: String,
    pub service: String,
    pub signals: Vec<Signal>,
    pub likely_causes: Vec<String>,
    pub safe_checks_executed: Vec<String>,
    pub recommended_next_checks: Vec<String>,
    pub recommended_fixes: Vec<String>,
    pub risks: Vec<String>,
    pub rollback_plan: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceTarget {
    Linux,
    Windows,
    Macos,
    Docker,
    K8s,
    Tomcat,
    Apache,
    Nginx,
    Haproxy,
    Iis,
    Redis,
    Memcached,
    Rabbitmq,
    Kafka,
    Mysql,
    Postgres,
    Sqlserver,
    Oracle,
    Mongodb,
}

impl ServiceTarget {
    pub fn as_str(&self) -> &'static str {
        match self {
            ServiceTarget::Linux => "linux",
            ServiceTarget::Windows => "windows",
            ServiceTarget::Macos => "macos",
            ServiceTarget::Docker => "docker",
            ServiceTarget::K8s => "k8s",
            ServiceTarget::Tomcat => "tomcat",
            ServiceTarget::Apache => "apache",
            ServiceTarget::Nginx => "nginx",
            ServiceTarget::Haproxy => "haproxy",
            ServiceTarget::Iis => "iis",
            ServiceTarget::Redis => "redis",
            ServiceTarget::Memcached => "memcached",
            ServiceTarget::Rabbitmq => "rabbitmq",
            ServiceTarget::Kafka => "kafka",
            ServiceTarget::Mysql => "mysql",
            ServiceTarget::Postgres => "postgres",
            ServiceTarget::Sqlserver => "sqlserver",
            ServiceTarget::Oracle => "oracle",
            ServiceTarget::Mongodb => "mongodb",
        }
    }
}

impl std::str::FromStr for ServiceTarget {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "linux" => Ok(ServiceTarget::Linux),
            "windows" => Ok(ServiceTarget::Windows),
            "macos" => Ok(ServiceTarget::Macos),
            "docker" => Ok(ServiceTarget::Docker),
            "k8s" | "kubernetes" => Ok(ServiceTarget::K8s),
            "tomcat" => Ok(ServiceTarget::Tomcat),
            "apache" => Ok(ServiceTarget::Apache),
            "nginx" => Ok(ServiceTarget::Nginx),
            "haproxy" => Ok(ServiceTarget::Haproxy),
            "iis" => Ok(ServiceTarget::Iis),
            "redis" => Ok(ServiceTarget::Redis),
            "memcached" => Ok(ServiceTarget::Memcached),
            "rabbitmq" => Ok(ServiceTarget::Rabbitmq),
            "kafka" => Ok(ServiceTarget::Kafka),
            "mysql" | "mariadb" => Ok(ServiceTarget::Mysql),
            "postgres" | "postgresql" => Ok(ServiceTarget::Postgres),
            "sqlserver" => Ok(ServiceTarget::Sqlserver),
            "oracle" => Ok(ServiceTarget::Oracle),
            "mongodb" => Ok(ServiceTarget::Mongodb),
            _ => Err(format!("unknown service target: {}", s)),
        }
    }
}
