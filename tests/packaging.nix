# Run in a checkout with nix eval --raw --file tests/packaging.nix.
let
  lib = ((import ../flake.nix).outputs { }).lib;
  name = "software-engineering-skill-compaction";
  source = ../skills + "/${name}";
  require = ok: why: if ok then true else throw why;
  same =
    path:
    require (
      builtins.hashFile "sha256" (source + "/${path}")
      == builtins.hashFile "sha256" (lib.skill + "/${path}")
    ) "The packaged bytes of ${path} differ from the requested skill. Check the flake source.";
  references = {
    "blind-review.md" = "regular";
    "protocol.md" = "regular";
  };
in
builtins.deepSeq [
  (require (builtins.readDir lib.skills == { ${name} = "directory"; })
    "The exported directory must contain only the named skill.")
  (require (lib.skills + "/${name}" == lib.skill)
    "The single skill must be the same directory exposed in the collection.")
  (require (builtins.readDir lib.skill == {
    "SKILL.md" = "regular";
    references = "directory";
  }) "Expected a guide with its reference directory and no other entries.")
  (require (builtins.readDir (lib.skill + "/references") == references)
    "The reference list changed. Review the links and update the package check.")
  (same "SKILL.md")
  (map (file: same "references/${file}") (builtins.attrNames references))
  (require (builtins.match "---\nname: ${name}\n.*" (builtins.readFile (lib.skill + "/SKILL.md")) != null)
    "The installed name must match the directory used for discovery.")
] "Verified the skill and both references.\n"
