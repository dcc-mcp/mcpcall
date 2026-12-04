const README: &str = include_str!("../README.md");

#[test]
fn readme_leads_with_the_official_cli_install_path() {
    let install_start = README
        .find("## Install")
        .expect("Install section must exist");
    let mcpcall_start = README
        .find("Install `mcpcall` when you need")
        .expect("mcpcall install section must exist");
    let install_section = &README[install_start..mcpcall_start];

    assert!(install_section.contains("install the official `dccmcp` CLI"));
    assert!(install_section.contains("install-cli.ps1"));
    assert!(install_section.contains("dccmcp --version"));
    assert!(install_section.contains("dcc-mcp-cli"));
}

#[test]
fn readme_documents_the_documentation_only_skill_exception() {
    let skill_start = README
        .find("## Agent Skill")
        .expect("Agent Skill section must exist");
    let skill_section = &README[skill_start..];

    assert!(skill_section.contains("skills/mcpcall"));
    assert!(skill_section.contains("documentation-only"));
    assert!(skill_section.contains("no `tools.yaml`"));
}
