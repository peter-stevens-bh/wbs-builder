[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidatePattern('^[a-z0-9]+(?:-[a-z0-9]+){1,3}$')]
    [string] $ShortName,

    [Parameter(Mandatory = $true)]
    [ValidateScript({ -not [string]::IsNullOrWhiteSpace($_) })]
    [string] $Description,

    [switch] $RequirementsApproved,

    [switch] $Provisional
)

$ErrorActionPreference = 'Stop'

function Invoke-Git {
    param([string[]] $Arguments)
    $output = & git.exe @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "git $($Arguments -join ' ') failed (exit $LASTEXITCODE)."
    }
    return $output
}

function Invoke-SpecKitJson {
    param([string] $Script, [string[]] $Arguments)
    if (-not (Test-Path -LiteralPath $Script -PathType Leaf)) {
        throw "Required Spec Kit script is missing: $Script"
    }
    $output = & bash $Script @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Spec Kit script $Script failed (exit $LASTEXITCODE)."
    }
    return (($output -join "`n") | ConvertFrom-Json)
}

function Assert-Ready {
    $branch = Invoke-Git -Arguments @('branch', '--show-current')
    if ($branch -ne 'master') {
        throw "New features require master; current branch is '$branch'. No branch was switched."
    }
    $pending = Invoke-Git -Arguments @('status', '--porcelain', '--untracked-files=all')
    if ($pending) {
        throw "New features require no staged, unstaged, or untracked changes:`n$($pending -join "`n")"
    }
}

if ($Provisional -and $RequirementsApproved) {
    throw 'Use either -Provisional or -RequirementsApproved, not both.'
}

if (-not $RequirementsApproved -and -not $Provisional) {
    throw 'Obtain explicit user approval of scope and acceptance criteria before initialization, or use -Provisional only for early full-route feature identity.'
}

$root = Invoke-Git -Arguments @('rev-parse', '--show-toplevel')
Push-Location -LiteralPath $root
try {
    Assert-Ready
    $scripts = Join-Path $root '.specify\scripts\bash'
    $identity = Invoke-SpecKitJson -Script (Join-Path $scripts 'create-new-feature.sh') `
        -Arguments @('--dry-run', '--json', '--short-name', $ShortName, $Description)
    if (-not $identity.DRY_RUN -or $identity.FEATURE_NUM -notmatch '^[0-9]{3,}$' -or
        $identity.BRANCH_NAME -ne "$($identity.FEATURE_NUM)-$ShortName") {
        throw 'Spec Kit returned an invalid sequential feature identity.'
    }

    $featureNumber = [int] $identity.FEATURE_NUM
    $existingNumbers = @()
    if (Test-Path -LiteralPath (Join-Path $root 'specs')) {
        $existingNumbers += Get-ChildItem -LiteralPath (Join-Path $root 'specs') -Directory |
            Where-Object Name -Match '^\d{3,}' |
            ForEach-Object { [int] ([regex]::Match($_.Name, '^\d{3,}').Value) }
    }
    $featurespecDirectory = Join-Path $root 'featurespecs'
    if (Test-Path -LiteralPath $featurespecDirectory) {
        $existingNumbers += Get-ChildItem -LiteralPath $featurespecDirectory -File |
            Where-Object Name -Match '^\d{3,}' |
            ForEach-Object { [int] ([regex]::Match($_.Name, '^\d{3,}').Value) }
    }
    if ($existingNumbers.Count -gt 0) {
        $featureNumber = [Math]::Max($featureNumber, ($existingNumbers | Measure-Object -Maximum).Maximum + 1)
    }
    $number = $featureNumber.ToString('000')
    $name = "$number-$ShortName"
    $directory = Join-Path $root "specs\$name"
    $legacyDirectory = Join-Path $root 'featurespecs'
    $legacyInput = Join-Path $legacyDirectory "$name.md"
    if ($RequirementsApproved -and (Test-Path -LiteralPath $directory)) {
        throw "Feature directory already exists: $directory"
    }
    if (Test-Path -LiteralPath $legacyInput) {
        throw "Feature input already exists: $legacyInput"
    }
    $refs = Invoke-Git -Arguments @('for-each-ref', '--format=%(refname)', 'refs/heads', 'refs/remotes')
    if ($refs | Where-Object { $_ -eq "refs/heads/$name" -or $_ -like "refs/remotes/*/$name" }) {
        throw "Feature branch already exists locally or in remote-tracking refs: $name"
    }
    Invoke-Git -Arguments @('check-ref-format', '--branch', $name) | Out-Null

    if ($RequirementsApproved) {
        $specTemplate = Invoke-SpecKitJson -Script (Join-Path $scripts 'resolve-template.sh') `
            -Arguments @('spec-template', '--json')
        $abstractTemplate = Invoke-SpecKitJson -Script (Join-Path $scripts 'resolve-template.sh') `
            -Arguments @('abstract-template', '--json')
        if ([string]::IsNullOrWhiteSpace($specTemplate.TEMPLATE_CONTENT) -or
            [string]::IsNullOrWhiteSpace($abstractTemplate.TEMPLATE_CONTENT)) {
            throw 'Required composed templates must not be empty.'
        }
        $spec = ([string] $specTemplate.TEMPLATE_CONTENT).Replace('[FEATURE NAME]', $ShortName).
            Replace('[DATE]', (Get-Date -Format 'yyyy-MM-dd')).Replace('[###-feature-name]', $name).
            Replace('[###]', $number).Replace('$ARGUMENTS', $Description)
        $abstract = ([string] $abstractTemplate.TEMPLATE_CONTENT).Replace('[FEATURE NAME]', $ShortName).
            Replace('[NNN or timestamp]', $number).
            Replace('[short-name]', $ShortName).Replace('[resolved-feature-name]', $name).
            Replace('[One concise paragraph describing the user outcome and scope.]', $Description)
    }

    Assert-Ready
    try {
        Invoke-Git -Arguments @('switch', '-c', $name) | Out-Null
        New-Item -ItemType Directory -Path $legacyDirectory -ErrorAction SilentlyContinue | Out-Null
        $encoding = New-Object System.Text.UTF8Encoding($false)
        if ($RequirementsApproved) {
            New-Item -ItemType Directory -Path $directory -ErrorAction Stop | Out-Null
            [System.IO.File]::WriteAllText((Join-Path $directory 'spec.md'), $spec, $encoding)
            [System.IO.File]::WriteAllText((Join-Path $directory 'abstract.md'), $abstract, $encoding)
            $legacyContent = @"
# $name

**Feature Number**: ``$number``

**Abstract**: $Description
"@
            [System.IO.File]::WriteAllText($legacyInput, $legacyContent, $encoding)
            $metadata = @{ feature_directory = "specs/$name" } | ConvertTo-Json
            [System.IO.File]::WriteAllText((Join-Path $root '.specify\feature.json'), $metadata, $encoding)
        }
        else {
            [System.IO.File]::WriteAllText($legacyInput, '', $encoding)
        }
    }
    catch {
        $cause = $_.Exception.Message
        $currentBranch = Invoke-Git -Arguments @('branch', '--show-current')
        throw "Initialization failed while creating '$name'; current branch is '$currentBranch'. Inspect '$directory', '$legacyInput', and .specify\feature.json before resuming; no files or branches were deleted. Cause: $cause"
    }

    @{
        BRANCH_NAME = $name
        FEATURE_NUM = $number
        SPECIFY_FEATURE_DIRECTORY = if ($RequirementsApproved) { $directory } else { $null }
        SPEC_FILE = if ($RequirementsApproved) { Join-Path $directory 'spec.md' } else { $null }
        ABSTRACT_FILE = if ($RequirementsApproved) { Join-Path $directory 'abstract.md' } else { $null }
        FEATURESPECS_FILE = $legacyInput
        PROVISIONAL = [bool] $Provisional
    } | ConvertTo-Json -Compress
}
finally {
    Pop-Location
}
