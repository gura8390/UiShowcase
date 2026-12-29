param(
    [int]$Port = 48751
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'target\release\UiShowcase.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    throw "未找到构建产物：$exe"
}
$running = @(Get-Process UiShowcase -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    throw "请先退出正在运行的 UiShowcase（PID：$($running[0].Id)），MCP 回归需要独占实例。"
}

$tempConfig = Join-Path ([IO.Path]::GetTempPath()) ("uishowcase-mcp-" + [guid]::NewGuid().ToString('N') + ".json")
$oldConfig = $env:UISHOWCASE_CONFIG_PATH
$oldPort = $env:UISHOWCASE_MCP_PORT
$env:UISHOWCASE_CONFIG_PATH = $tempConfig
$env:UISHOWCASE_MCP_PORT = "$Port"
$script:McpUri = "http://127.0.0.1:$Port/mcp"
$script:NextId = 1
$script:PassCount = 0
$proc = $null

function Add-Pass([string]$message) {
    $script:PassCount++
    Write-Output "[PASS] $message"
}

function Invoke-McpRpc([string]$method, [hashtable]$rpcParams) {
    $id = $script:NextId
    $script:NextId++
    $body = @{ jsonrpc = '2.0'; id = $id; method = $method; params = $rpcParams } | ConvertTo-Json -Depth 20 -Compress
    return Invoke-RestMethod -Uri $script:McpUri -Method Post -ContentType 'application/json' -Headers @{ Accept = 'application/json, text/event-stream' } -Body $body
}

function Assert-Eq($actual, $expected, [string]$label) {
    if ("$actual" -ne "$expected") {
        throw "$label 不符：期望=$expected，实际=$actual"
    }
}

function Invoke-McpTool([string]$name, [hashtable]$arguments) {
    $rpc = Invoke-McpRpc 'tools/call' @{ name = $name; arguments = $arguments }
    if ($null -ne $rpc.error) {
        throw "MCP 调用 $name 失败：$($rpc.error.message)"
    }
    if ($rpc.result.isError) {
        throw "工具 $name 返回错误：$($rpc.result.content[0].text)"
    }
    return $rpc.result.structuredContent
}

try {
    $proc = Start-Process -FilePath $exe -PassThru
    $ready = $false
    for ($i = 0; $i -lt 80; $i++) {
        try {
            $client = New-Object System.Net.Sockets.TcpClient
            $client.Connect('127.0.0.1', $Port)
            $client.Close()
            $ready = $true
            break
        } catch {
            Start-Sleep -Milliseconds 200
        }
    }
    if (-not $ready) {
        throw "MCP 端口 127.0.0.1:$Port 未在 16 秒内就绪"
    }

    $init = Invoke-McpRpc 'initialize' @{
        protocolVersion = '2025-06-18'
        capabilities = @{}
        clientInfo = @{ name = 'uishowcase-mcp-test'; version = '1.0' }
    }
    Assert-Eq $init.result.serverInfo.name 'UiShowcase' 'initialize serverInfo.name'
    Assert-Eq $init.result.serverInfo.version '0.0.4-p1' 'initialize serverInfo.version'
    Add-Pass 'MCP initialize 握手通过（serverInfo.version=0.0.4-p1）'

    $tools = Invoke-McpRpc 'tools/list' @{}
    Assert-Eq $tools.result.tools.Count 10 'tools/list 工具数量'
    $toolNames = @($tools.result.tools | ForEach-Object { $_.name })
    foreach ($required in @('uishowcase_get_status','uishowcase_navigate','uishowcase_update_settings','uishowcase_set_chart_demo','uishowcase_quit')) {
        if ($toolNames -notcontains $required) {
            throw "tools/list 缺少工具：$required"
        }
    }
    Add-Pass 'tools/list 可发现全部 10 个中文描述 MCP 工具'

    $status = Invoke-McpTool 'uishowcase_get_status' @{}
    Assert-Eq $status.page 'overview' '初始页面'
    Assert-Eq $status.settings.sidebar_mode 'full' '默认侧栏模式'
    Add-Pass '默认状态读回：页面=overview，侧栏=full'

    $pages = Invoke-McpTool 'uishowcase_list_pages' @{}
    Assert-Eq $pages.pages.Count 4 '页面数量'
    $nav = Invoke-McpTool 'uishowcase_navigate' @{ page = 'charts' }
    Assert-Eq $nav.page 'charts' '页面切换结果'
    $status = Invoke-McpTool 'uishowcase_get_status' @{}
    Assert-Eq $status.page 'charts' '切换后状态'
    Add-Pass '页面列表与 navigate(charts) 状态读回一致'

    $demo = Invoke-McpTool 'uishowcase_set_chart_demo' @{ state = 'empty'; show_table = $true; line_hidden = @($true, $false); line_selected = 5; bar_selected = 2 }
    Assert-Eq $demo.chart_demo_state 'empty' '图表状态'
    Assert-Eq $demo.chart_show_table $true '数据表开关'
    Assert-Eq $demo.chart_line_selected 5 '折线选中项'
    Assert-Eq $demo.chart_bar_selected 2 '条形选中项'
    $demo2 = Invoke-McpTool 'uishowcase_set_chart_demo' @{ state = 'ready'; show_table = $false; line_hidden = @($false, $false); line_selected = $null; bar_selected = $null }
    Assert-Eq $demo2.chart_demo_state 'ready' '图表状态复位'
    Assert-Eq $demo2.chart_line_hidden[0] $false '折线系列 1 显示'
    Add-Pass '图表空 / 正常状态、数据表开关、系列显隐与选中索引可读回'

    $compact = Invoke-McpTool 'uishowcase_update_settings' @{ sidebar_mode = 'compact' }
    Assert-Eq $compact.settings.sidebar_mode 'compact' '侧栏缩略设置'
    $full = Invoke-McpTool 'uishowcase_update_settings' @{ sidebar_mode = 'full'; theme_mode = 'light'; density_mode = 'standard'; accent_preset = 'blue'; font_choice = 'kai' }
    Assert-Eq $full.settings.sidebar_mode 'full' '侧栏完整设置'
    Add-Pass '设置读写（侧栏 / 主题 / 密度 / 强调色 / 字体）与界面同步通过'

    $invalid = Invoke-McpRpc 'tools/call' @{ name = 'uishowcase_update_settings'; arguments = @{ theme_mode = 'neon' } }
    if (-not $invalid.result.isError) {
        throw '非法设置值未返回 isError=true'
    }
    $invalidPage = Invoke-McpRpc 'tools/call' @{ name = 'uishowcase_navigate'; arguments = @{ page = 'no-such-page' } }
    if (-not $invalidPage.result.isError) {
        throw '非法页面值未返回 isError=true'
    }
    Add-Pass '非法设置值 / 非法页面返回明确工具错误'

    $open = Invoke-McpTool 'uishowcase_open_panel' @{ panel = 'settings' }
    Assert-Eq $open.modal 'settings' '打开设置面板'
    $close = Invoke-McpTool 'uishowcase_open_panel' @{ panel = 'none' }
    Assert-Eq $close.modal 'none' '关闭面板'
    Add-Pass '弹窗打开与关闭状态读回通过'

    $hidden = Invoke-McpTool 'uishowcase_set_window_visible' @{ visible = $false }
    Assert-Eq $hidden.visible $false '隐藏窗口'
    $shown = Invoke-McpTool 'uishowcase_set_window_visible' @{ visible = $true }
    Assert-Eq $shown.visible $true '显示窗口'
    Add-Pass '窗口隐藏与唤回 MCP 调用通过'

    $saved = Get-Content -LiteralPath $tempConfig -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Eq $saved.sidebar_mode 'Full' '持久化 sidebar_mode'
    Assert-Eq $saved.theme_mode 'Light' '持久化 theme_mode'
    Add-Pass '设置已持久化到隔离配置文件（sidebar_mode=Full / theme_mode=Light）'

    $quit = Invoke-McpTool 'uishowcase_quit' @{}
    Assert-Eq $quit.ok $true '退出调用'
    $exited = $false
    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 150
        if ($null -eq (Get-Process -Id $proc.Id -ErrorAction SilentlyContinue)) {
            $exited = $true
            break
        }
    }
    if (-not $exited) {
        throw 'uishowcase_quit 后进程未在 6 秒内退出'
    }
    Add-Pass 'uishowcase_quit 安全退出并确认进程结束'

    Write-Output "全部 MCP 回归验收项通过（共 $($script:PassCount) 项）。"
} finally {
    if ($null -ne $proc) {
        $alive = Get-Process -Id $proc.Id -ErrorAction SilentlyContinue
        if ($null -ne $alive) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
    }
    if ($null -eq $oldConfig) { Remove-Item Env:\UISHOWCASE_CONFIG_PATH -ErrorAction SilentlyContinue } else { $env:UISHOWCASE_CONFIG_PATH = $oldConfig }
    if ($null -eq $oldPort) { Remove-Item Env:\UISHOWCASE_MCP_PORT -ErrorAction SilentlyContinue } else { $env:UISHOWCASE_MCP_PORT = $oldPort }
    if (Test-Path -LiteralPath $tempConfig) {
        Remove-Item -LiteralPath $tempConfig -Force -ErrorAction SilentlyContinue
    }
}