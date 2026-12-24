$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $PSScriptRoot).Parent.Parent.Parent.Parent.FullName
$initializer = Join-Path $PSScriptRoot 'initialize-feature.ps1'
$temporary = Join-Path ([System.IO.Path]::GetTempPath()) ("wbs-feature-tests-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $temporary | Out-Null
$script:passed = 0
$startingLocation = Get-Location

function Assert-True {
    param([bool] $Condition, [string] $Message)
    if (-not $Condition) { throw $Message }
}

function Git {
    param([string[]] $Arguments)
    $output = & git.exe @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Fixture Git command failed: $($Arguments -join ' ')" }
    return $output
}

function New-Fixture {
    param([string] $Name)
    $path = Join-Path $temporary $Name
    $scripts = Join-Path $path '.specify\scripts\bash'
    $templates = Join-Path $path '.specify\templates'
    New-Item -ItemType Directory -Path $scripts, $templates | Out-Null
    foreach ($file in @('common.sh', 'create-new-feature.sh', 'resolve-template.sh')) {
        Copy-Item -LiteralPath (Join-Path $root ".specify\scripts\bash\$file") -Destination $scripts
    }
    foreach ($file in @('spec-template.md', 'abstract-template.md')) {
        Copy-Item -LiteralPath (Join-Path $root ".specify\templates\$file") -Destination $templates
    }
    Push-Location -LiteralPath $path
    Git -Arguments @('init', '--initial-branch=master') | Out-Null
    Git -Arguments @('config', 'user.name', 'Workflow Test') | Out-Null
    Git -Arguments @('config', 'user.email', 'workflow-test@example.invalid') | Out-Null
    Git -Arguments @('config', 'commit.gpgsign', 'false') | Out-Null
    Git -Arguments @('config', 'core.autocrlf', 'false') | Out-Null
    Git -Arguments @('add', '.') | Out-Null
    Git -Arguments @('commit', '-m', 'Fixture') | Out-Null
}

function Assert-Rejected {
    param(
        [string] $Expected,
        [switch] $WithoutApproval,
        [switch] $ExistingFeatureInput
    )
    $message = $null
    try {
        & $initializer -ShortName 'test-feature' -Description 'Approved test feature' `
            -RequirementsApproved:(-not $WithoutApproval) | Out-Null
    }
    catch { $message = $_.Exception.Message }
    Assert-True ($null -ne $message -and $message -match $Expected) "Expected rejection '$Expected'; got '$message'."
    Assert-True (-not (Test-Path -LiteralPath 'specs\001-test-feature')) 'Rejected initialization created a feature folder.'
    if (-not $ExistingFeatureInput) {
        Assert-True (-not (Test-Path -LiteralPath 'featurespecs\001-test-feature.md')) 'Rejected initialization created a feature input.'
    }
    Assert-True (-not (Test-Path -LiteralPath '.specify\feature.json')) 'Rejected initialization changed selected-feature metadata.'
}

function Test-Scenario {
    param([string] $Name, [scriptblock] $Body)
    New-Fixture $Name
    try {
        & $Body
        $script:passed++
        Write-Host "PASS $Name"
    }
    finally { Pop-Location }
}

try {
    Test-Scenario 'approval-required' {
        Assert-Rejected 'explicit user approval' -WithoutApproval
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq 'master') 'Approval failure switched branches.'
    }
    Test-Scenario 'wrong-branch' {
        Git -Arguments @('switch', '-c', 'existing-feature') | Out-Null
        Assert-Rejected 'require master'
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq 'existing-feature') 'Wrong-branch failure switched branches.'
    }
    Test-Scenario 'untracked' {
        Set-Content -LiteralPath 'pending.txt' -Value 'Preserve me'
        Assert-Rejected 'untracked changes'
        Assert-True ((Get-Content -LiteralPath 'pending.txt') -eq 'Preserve me') 'Untracked work changed.'
    }
    Test-Scenario 'unstaged' {
        Add-Content -LiteralPath '.specify\templates\spec-template.md' -Value 'Pending'
        Assert-Rejected 'unstaged'
    }
    Test-Scenario 'staged' {
        Set-Content -LiteralPath 'pending.txt' -Value 'Staged'
        Git -Arguments @('add', 'pending.txt') | Out-Null
        Assert-Rejected 'staged'
    }
    Test-Scenario 'branch-collision' {
        Git -Arguments @('branch', '001-test-feature') | Out-Null
        Assert-Rejected 'branch already exists'
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq 'master') 'Collision switched branches.'
    }
    Test-Scenario 'remote-branch-collision' {
        Git -Arguments @('update-ref', 'refs/remotes/origin/001-test-feature', 'HEAD') | Out-Null
        Assert-Rejected 'branch already exists'
    }
    Test-Scenario 'provisional-branch-only' {
        $result = (& $initializer -ShortName 'test-feature' -Description 'Abstract placeholder' `
            -Provisional) | ConvertFrom-Json
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq '001-test-feature') 'Provisional initiation did not create the feature branch.'
        Assert-True ((Test-Path -LiteralPath $result.FEATURESPECS_FILE) -and
            (Get-Item -LiteralPath $result.FEATURESPECS_FILE).Length -eq 0) 'Provisional feature input is not empty.'
        Assert-True (-not (Test-Path -LiteralPath 'specs\001-test-feature')) 'Provisional initiation created Spec Kit files.'
        Assert-True (-not (Test-Path -LiteralPath '.specify\feature.json')) 'Provisional initiation created selected-feature metadata.'
        Assert-True ($null -eq $result.SPECIFY_FEATURE_DIRECTORY -and
            $null -eq $result.SPEC_FILE -and $null -eq $result.ABSTRACT_FILE) 'Provisional result advertised Spec Kit paths.'
    }
    Test-Scenario 'provisional-number-includes-lightweight-features' {
        New-Item -ItemType Directory -Path 'featurespecs' | Out-Null
        Set-Content -LiteralPath 'featurespecs\013-existing-feature.md' -Value ''
        Git -Arguments @('add', '.') | Out-Null
        Git -Arguments @('commit', '-m', 'Existing lightweight feature') | Out-Null
        $result = (& $initializer -ShortName 'test-feature' -Description 'Next feature' `
            -Provisional) | ConvertFrom-Json
        Assert-True ($result.FEATURE_NUM -eq '014' -and $result.BRANCH_NAME -eq '014-test-feature') 'Lightweight feature number was skipped.'
        Assert-True (Test-Path -LiteralPath 'featurespecs\014-test-feature.md') 'Correct numbered feature input was not created.'
    }
    Test-Scenario 'template-failure' {
        Git -Arguments @('rm', '.specify/templates/abstract-template.md') | Out-Null
        Git -Arguments @('commit', '-m', 'Remove required template') | Out-Null
        Assert-Rejected 'Spec Kit script'
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq 'master') 'Template failure switched branches.'
    }
    Test-Scenario 'checkout-failure' {
        [System.IO.File]::WriteAllText((Join-Path $PWD '.git\hooks\post-checkout'), "#!/bin/sh`nexit 1`n")
        Assert-Rejected 'Initialization failed'
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq '001-test-feature') 'Partial checkout state was not preserved.'
    }
    Test-Scenario 'write-failure' {
        Set-Content -LiteralPath 'specs' -Value 'A file blocks directory creation'
        Git -Arguments @('add', 'specs') | Out-Null
        Git -Arguments @('commit', '-m', 'Block specs directory creation') | Out-Null
        Assert-Rejected 'Initialization failed'
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq '001-test-feature') 'Partial initialization state was not preserved.'
        Assert-True ((Get-Content -LiteralPath 'specs') -eq 'A file blocks directory creation') 'Existing blocker was overwritten.'
    }
    Test-Scenario 'successful-numbered-initialization' {
        New-Item -ItemType Directory -Path 'specs\007-existing' | Out-Null
        Set-Content -LiteralPath 'specs\007-existing\spec.md' -Value 'Existing feature'
        Git -Arguments @('add', '.') | Out-Null
        Git -Arguments @('commit', '-m', 'Existing numbered feature') | Out-Null
        $result = (& $initializer -ShortName 'test-feature' -Description 'Outcome with "quotes" and a backslash \.' `
            -RequirementsApproved) | ConvertFrom-Json
        Assert-True ($result.FEATURE_NUM -eq '008' -and $result.BRANCH_NAME -eq '008-test-feature') 'Incorrect next identity.'
        Assert-True ((Git -Arguments @('branch', '--show-current')) -eq $result.BRANCH_NAME) 'Feature branch not checked out.'
        $spec = Get-Content -LiteralPath $result.SPEC_FILE -Raw
        $abstract = Get-Content -LiteralPath $result.ABSTRACT_FILE -Raw
        $legacyInput = Get-Content -LiteralPath $result.FEATURESPECS_FILE -Raw
        Assert-True ($spec.Contains('008-test-feature') -and $spec.Contains('**Feature Number**: `008`')) 'Spec identity not populated.'
        Assert-True ($abstract.Contains('Outcome with "quotes" and a backslash \.')) 'Abstract lost description characters.'
        Assert-True ($legacyInput.Contains('# 008-test-feature')) 'Feature input does not use the branch identity.'
        Assert-True ($legacyInput.Contains('**Abstract**: Outcome with "quotes" and a backslash \.')) 'Feature input lost the abstract.'
        Assert-True (-not $abstract.Contains('- [x]')) 'Initializer marked unverified milestones complete.'
        $metadata = Get-Content -LiteralPath '.specify\feature.json' -Raw | ConvertFrom-Json
        Assert-True ($metadata.feature_directory -eq 'specs/008-test-feature') 'Wrong selected-feature metadata.'
        Assert-True ((Get-Content -LiteralPath 'specs\007-existing\spec.md') -eq 'Existing feature') 'Existing feature overwritten.'
    }
    Test-Scenario 'composed-override' {
        New-Item -ItemType Directory -Path '.specify\templates\overrides' | Out-Null
        Set-Content -LiteralPath '.specify\templates\overrides\spec-template.md' -Value '# Approved override [FEATURE NAME]'
        Git -Arguments @('add', '.') | Out-Null
        Git -Arguments @('commit', '-m', 'Template override') | Out-Null
        $result = (& $initializer -ShortName 'test-feature' -Description 'Approved outcome' -RequirementsApproved) | ConvertFrom-Json
        Assert-True ((Get-Content -LiteralPath $result.SPEC_FILE -Raw).Contains('# Approved override test-feature')) 'Active template override ignored.'
    }
    Write-Host "$script:passed initializer scenarios passed."
}
finally {
    Set-Location -LiteralPath $startingLocation.Path
    Remove-Item -LiteralPath $temporary -Recurse -Force
}
