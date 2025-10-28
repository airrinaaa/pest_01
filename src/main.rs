use pest::Parser;
#[derive(pest_derive::Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;

fn main() -> anyhow::Result<()>{
    let a = Grammar::parse(Rule::file, "99,-1.101,56.7,-0.53\n")?;
    println!("{:?}", a);
    Ok(())
}
