{
  description = "Software engineering skill compaction for the experiment designer";

  outputs =
    _:
    let
      slug = "software-engineering-skill-compaction";
      skills = builtins.path {
        path = ./skills;
        name = "compaction-skills";
      };
    in
    {
      lib = {
        inherit skills;
        skill = skills + "/${slug}";
      };
    };
}
