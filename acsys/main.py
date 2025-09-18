import click
import _acsys_rust

@click.group()
def cli():
    pass

@cli.command()
@click.argument("a", type=int)
@click.argument("b", type=int)
def sum(a, b):
    """Prints the sum of two numbers."""
    result = _acsys_rust.sum_as_string(a, b)
    click.echo(result)

if __name__ == "__main__":
    cli()
