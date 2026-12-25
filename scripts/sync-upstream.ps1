param(
    [Parameter(Mandatory=$true)]
    [string]$UpstreamTag
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

Write-Host "Fetching upstream tag $UpstreamTag..."
git -C $repo fetch upstream "refs/tags/${UpstreamTag}:refs/tags/${UpstreamTag}" --no-tags
if ($LASTEXITCODE -ne 0) { throw "Failed to fetch $UpstreamTag" }

Write-Host "Updating upstream mirror branch..."
git -C $repo branch -f upstream $UpstreamTag
git -C $repo push -f origin upstream

Write-Host "Merging $UpstreamTag into current branch..."
git -C $repo merge --no-edit $UpstreamTag
if ($LASTEXITCODE -ne 0) {
    Write-Warning "Merge has conflicts. Resolve them, commit, then run: git tag ${UpstreamTag}-rui.1 && git push origin main --tags"
    exit 1
}

Write-Host "Done! Next step to build & publish for customers:"
Write-Host "  git tag ${UpstreamTag}-rui.1"
Write-Host "  git push origin main --tags"
