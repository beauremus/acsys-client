#!/usr/bin/env python3

import sys

sys.path.insert(0, "/home/beau/Projects/personal/rust/acsys")

import click
from acsys import get_data_point, get_data_points, DataPoint
import json
from rich.console import Console
from rich.table import Table

console = Console()


@click.group()
def cli():
    pass


@cli.command()
@click.argument("drf_strings", type=str, nargs=-1)
def get(drf_strings):
    """Gets data points for a given list of DRF strings."""
    data_points = get_data_points(drf_strings)

    if sys.stdout.isatty():
        # Output to terminal (human-readable table)
        table = Table(title="Acsys Data Points")
        table.add_column("DRF", style="cyan")
        table.add_column("Value", style="magenta")
        table.add_column("Timestamp", style="green")
        for dp in data_points:
            table.add_row(dp.drf, dp.value, str(dp.timestamp))
        console.print(table)
    else:
        # Output piped (machine-readable JSON)
        output = [
            {
                "drf": dp.drf,
                "value": dp.value,
                "timestamp": dp.timestamp,
            }
            for dp in data_points
        ]
        click.echo(json.dumps(output))


if __name__ == "__main__":
    cli()
