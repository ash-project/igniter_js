# SPDX-FileCopyrightText: 2024 igniter_js contributors <https://github.com/ash-project/igniter_js/graphs.contributors>
#
# SPDX-License-Identifier: MIT

defmodule IgniterJs.DeepSourceTest do
  @moduledoc """
  A deeply nested source, or a long chain, is read or refused with an error.

  Each source is read by every kind of call in a separate Erlang system, so one that is not read
  fails its own test and no other.
  """

  use ExUnit.Case, async: true

  alias IgniterJs.Parsers.Javascript.{Formatter, Parser}

  @times 5_000

  # {a name, what comes first, what is repeated, what is repeated after it, the end}
  @sources [
    {"parentheses", "x = ", "(", ")", ";"},
    {"lists", "x = ", "[", "]", ";"},
    {"lists left open", "x = ", "[", "", ""},
    {"objects", "x = ", "{a:", "}", ";"},
    {"arrow functions", "x = ", "()=>{", "}", ";"},
    {"templates", "x = ", "`${", "}`", ";"},
    {"JSX elements", "x = ", "<a>", "</a>", ";"},
    {"a long negation", "x = ", "!", "", "1;"},
    {"a long sum", "x = 1", "+a", "", ";"},
    {"a long power", "x = 1", "**a", "", ";"},
    {"a long condition", "x = ", "a?b:", "", "1;"},
    {"a long assignment", "", "a=", "", "1;"},
    {"a long member chain", "x = a", ".b", "", ";"},
    {"a long call chain", "x = a", "()", "", ";"},
    {"a long else-if", "", "if(a){}else ", "", "{}"}
  ]

  for {name, first, open, close, last} <- @sources do
    test "#{name}" do
      source =
        unquote(first) <>
          middle(unquote(open), unquote(close)) <> unquote(last)

      {:ok, peer, _node} = :peer.start_link(%{connection: 0})
      :ok = :peer.call(peer, :code, :add_pathsa, [:code.get_path()])

      for {module, function, args} <- [
            {Formatter, :format, [source]},
            {Parser, :insert_imports, [source, ~s(import a from "./a.js";)]},
            {Parser, :extend_var_object_by_object_names, ["const M = {};\n" <> source, "M", "A"]},
            {Parser, :ast_to_estree, [source, :content, [dialect: "jsx"]]},
            {Parser, :statistics, [source]}
          ] do
        assert {status, _function, _answer} = :peer.call(peer, module, function, args, 60_000)
        assert status in [:ok, :error]
      end

      :peer.stop(peer)
    end
  end

  # What stands between the opening and the closing halves of an element is a value.
  defp middle(open, ""), do: String.duplicate(open, @times)
  defp middle("{a:" = open, close), do: nest(open, "1", close)
  defp middle("`${" = open, close), do: nest(open, "1", close)
  defp middle("(" = open, close), do: nest(open, "1", close)
  defp middle(open, close), do: nest(open, "", close)

  defp nest(open, value, close),
    do: String.duplicate(open, @times) <> value <> String.duplicate(close, @times)
end
