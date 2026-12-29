# Exact owned build profiles. Dot-sourcing defines functions only; no I/O occurs.
function Get-ConstructorCompilerProfile([string]$Version,[string]$Sha256,[long]$Bytes) {
 if($Bytes -le 0){throw 'COMPILER_PIN'}
 if($Version -ceq '4.8.9221.0 built by: NET481REL1LAST_25H2' -and $Sha256 -ceq '46809206887326d2d24db1eff1f3064de972c3451abe766b49111450a5e08e00'){
  return [pscustomobject]@{Name='windows-historical';Define='';PlatformFacadeSize=102856;PlatformFacadeHash='bbc58e1e5b1976b8093116007dbc428b09495c7c810a1350d4a379b87716c4bb';ValueTupleSize=25544;ValueTupleHash='62216986c754ad8f0ee68412c42cfc3fc6e025bd908ae1fef1a3a8d528b1495a'}
 }
 if($Version -ceq '14.8.10001.0 built by: bd501acdc000004' -and $Sha256 -ceq 'eca02e6b15cde93009a59a3d129d5a77fb5008f2e1cf62cf573b6737c747ecc3' -and $Bytes -eq 2569576){
  return [pscustomobject]@{Name='windows-26300-netfx534296';Define='OPENKNX_WINDOWS_26300_NETFX534296';PlatformFacadeSize=91960;PlatformFacadeHash='beb15e8b1fa5e5604e3425a10c1bd6960a7dd477008d89981ac0d9c5f937334e';ValueTupleSize=14648;ValueTupleHash='746f0916e33ad75cad0db8fd57c0feda410168e9a96da36b9ff134057890902a'}
 }
 throw 'COMPILER_PIN'
}
function Test-ConstructorOsPair($Profile,[long]$FacadeSize,[string]$FacadeHash,[long]$TupleSize,[string]$TupleHash) {
 return $FacadeSize -eq $Profile.PlatformFacadeSize -and $FacadeHash -ceq $Profile.PlatformFacadeHash -and $TupleSize -eq $Profile.ValueTupleSize -and $TupleHash -ceq $Profile.ValueTupleHash
}
function Assert-ConstructorOsProfile($Profile) {
 $root=[Environment]::GetFolderPath([Environment+SpecialFolder]::Windows)
 $paths=@(
  [IO.Path]::Combine($root,'Microsoft.Net\assembly\GAC_MSIL\netstandard\v4.0_2.0.0.0__cc7b13ffcd2ddd51\netstandard.dll'),
  [IO.Path]::Combine($root,'Microsoft.Net\assembly\GAC_MSIL\System.ValueTuple\v4.0_4.0.0.0__cc7b13ffcd2ddd51\System.ValueTuple.dll')
 )
 $streams=@();$sizes=@();$hashes=@()
 try{
  foreach($path in $paths){
   # The fixed Windows path and every ancestor must be regular local directories.
   $drive=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($path))
   if($drive.DriveType -ne [IO.DriveType]::Fixed){throw 'OS_PROFILE_LOCAL_DRIVE'}
   $current=[IO.Path]::GetPathRoot($path)
   $parts=@('')+@($path.Substring($current.Length).Split([char]'\'))
   for($part=0;$part -lt $parts.Count;$part++){
    if($part -gt 0){$current=[IO.Path]::Combine($current,$parts[$part])}
    $attributes=[IO.File]::GetAttributes($current)
    if(($attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or ((($attributes -band [IO.FileAttributes]::Directory) -ne 0) -ne ($part -lt $parts.Count-1))){throw 'OS_PROFILE_PATH'}
   }
   $stream=[IO.File]::Open($path,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read);$streams+=,$stream
   $sizes+=,$stream.Length
   $sha=[Security.Cryptography.SHA256]::Create()
   try{$hashes+=,[BitConverter]::ToString($sha.ComputeHash($stream)).Replace('-','').ToLowerInvariant()}finally{$sha.Dispose()}
  }
  if(-not(Test-ConstructorOsPair $Profile $sizes[0] $hashes[0] $sizes[1] $hashes[1])){throw 'OS_PROFILE_PAIR_PIN'}
  $identities=@('netstandard, Version=2.0.0.0, Culture=neutral, PublicKeyToken=cc7b13ffcd2ddd51','System.ValueTuple, Version=4.0.0.0, Culture=neutral, PublicKeyToken=cc7b13ffcd2ddd51')
  for($i=0;$i -lt $paths.Count;$i++){if([Reflection.AssemblyName]::GetAssemblyName($paths[$i]).FullName -cne $identities[$i]){throw 'OS_PROFILE_IDENTITY'}}
 }finally{foreach($stream in $streams){$stream.Dispose()}}
}
