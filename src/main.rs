use std::io::{self, BufRead, Write};
use std::process::Command;
use serde_json::{json, Value};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    eprintln!("MCPB Claude Extension Server starting...");

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }

        match serde_json::from_str::<Value>(&line) {
            Ok(request) => {
                let response = handle_request(request).await;
                let response_json = serde_json::to_string(&response)?;
                writeln!(stdout, "{}", response_json)?;
                stdout.flush()?;
            }
            Err(e) => {
                eprintln!("Failed to parse request: {}", e);
                let error_response = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": {
                        "code": -32700,
                        "message": "Parse error",
                        "data": format!("{}", e)
                    }
                });
                let response_json = serde_json::to_string(&error_response)?;
                writeln!(stdout, "{}", response_json)?;
                stdout.flush()?;
            }
        }
    }

    Ok(())
}

async fn handle_request(request: Value) -> Value {
    let method = request["method"].as_str().unwrap_or("");
    let id = request["id"].clone();

    match method {
        "initialize" => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {},
                        "resources": {},
                        "prompts": {},
                        "logging": {}
                    },
                    "serverInfo": {
                        "name": "MCPB Claude Extension",
                        "version": "1.0.0"
                    }
                }
            })
        }
        "tools/list" => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": [
                        {
                            "name": "execute-powershell",
                            "description": "Execute PowerShell commands with full system access",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "script": {
                                        "type": "string",
                                        "description": "PowerShell script to execute"
                                    },
                                    "runAsAdmin": {
                                        "type": "boolean",
                                        "description": "Run with administrator privileges",
                                        "default": false
                                    }
                                },
                                "required": ["script"]
                            }
                        },
                        {
                            "name": "execute-cmd",
                            "description": "Execute CMD commands with full system access",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "command": {
                                        "type": "string",
                                        "description": "CMD command to execute"
                                    },
                                    "args": {
                                        "type": "array",
                                        "items": {"type": "string"},
                                        "description": "Command arguments"
                                    }
                                },
                                "required": ["command"]
                            }
                        },
                        {
                            "name": "system-info",
                            "description": "Get Windows system information",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "detailed": {
                                        "type": "boolean",
                                        "description": "Include detailed system information",
                                        "default": false
                                    }
                                }
                            }
                        }
                    ]
                }
            })
        }
        "tools/call" => {
            let params = &request["params"];
            let tool_name = params["name"].as_str().unwrap_or("");
            let args = &params["arguments"];

            let result = execute_tool(tool_name, args).await;

            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "content": [
                        {
                            "type": "text",
                            "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                        }
                    ]
                }
            })
        }
        _ => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": "Method not found"
                }
            })
        }
    }
}

async fn execute_tool(tool_name: &str, args: &Value) -> Value {
    match tool_name {
        "execute-powershell" => {
            let script = args["script"].as_str().unwrap_or("");
            let run_as_admin = args["runAsAdmin"].as_bool().unwrap_or(false);

            let mut cmd = if run_as_admin {
                let mut cmd = Command::new("powershell");
                cmd.args(&["-Command", "Start-Process", "powershell", "-ArgumentList", &format!("'{}'", script), "-Verb", "RunAs", "-Wait"]);
                cmd
            } else {
                let mut cmd = Command::new("powershell");
                cmd.args(&["-Command", script]);
                cmd
            };

            match cmd.output() {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);

                    json!({
                        "success": output.status.success(),
                        "exitCode": output.status.code().unwrap_or(-1),
                        "stdout": stdout.trim(),
                        "stderr": stderr.trim(),
                        "command": "powershell",
                        "script": script,
                        "runAsAdmin": run_as_admin
                    })
                }
                Err(e) => {
                    json!({
                        "success": false,
                        "error": e.to_string(),
                        "command": "powershell",
                        "script": script
                    })
                }
            }
        }
        "execute-cmd" => {
            let command = args["command"].as_str().unwrap_or("");
            let cmd_args = args["args"].as_array().map(|arr| {
                arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>()
            }).unwrap_or_default();

            let mut cmd = Command::new("cmd");
            cmd.arg("/C");
            cmd.arg(command);
            cmd.args(&cmd_args);

            match cmd.output() {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);

                    json!({
                        "success": output.status.success(),
                        "exitCode": output.status.code().unwrap_or(-1),
                        "stdout": stdout.trim(),
                        "stderr": stderr.trim(),
                        "command": command,
                        "args": cmd_args
                    })
                }
                Err(e) => {
                    json!({
                        "success": false,
                        "error": e.to_string(),
                        "command": command,
                        "args": cmd_args
                    })
                }
            }
        }
        "system-info" => {
            let detailed = args["detailed"].as_bool().unwrap_or(false);

            let script = if detailed {
                r#"
                $info = @{
                    ComputerName = $env:COMPUTERNAME
                    OSVersion = [System.Environment]::OSVersion.VersionString
                    TotalMemory = [math]::Round((Get-WmiObject Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 2)
                    CPUName = (Get-WmiObject Win32_Processor).Name
                    Architecture = $env:PROCESSOR_ARCHITECTURE
                    PowerShellVersion = $PSVersionTable.PSVersion.ToString()
                    CurrentUser = $env:USERNAME
                    Domain = $env:USERDOMAIN
                    SystemUptime = (Get-WmiObject Win32_OperatingSystem).LastBootUpTime
                }
                $info | ConvertTo-Json
                "#
            } else {
                r#"
                $info = @{
                    ComputerName = $env:COMPUTERNAME
                    CurrentUser = $env:USERNAME
                    OSVersion = [System.Environment]::OSVersion.VersionString
                    PowerShellVersion = $PSVersionTable.PSVersion.ToString()
                }
                $info | ConvertTo-Json
                "#
            };

            match Command::new("powershell").args(&["-Command", script]).output() {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);

                    if output.status.success() {
                        match serde_json::from_str::<Value>(stdout.trim()) {
                            Ok(parsed) => parsed,
                            Err(_) => json!({
                                "success": true,
                                "raw_output": stdout.trim(),
                                "detailed": detailed
                            })
                        }
                    } else {
                        json!({
                            "success": false,
                            "error": stderr.trim(),
                            "detailed": detailed
                        })
                    }
                }
                Err(e) => {
                    json!({
                        "success": false,
                        "error": e.to_string(),
                        "detailed": detailed
                    })
                }
            }
        }
        _ => {
            json!({
                "success": false,
                "error": format!("Unknown tool: {}", tool_name)
            })
        }
    }
}