# SPDX-FileCopyrightText: 2024 igniter_js contributors <https://github.com/ash-project/igniter_js/graphs/contributors>
#
# SPDX-License-Identifier: MIT

defmodule IgniterJs.MixProject do
  use Mix.Project
  @version "0.5.2"
  @source_url "https://github.com/ash-project/igniter_js"

  @description """
  Javascript codemods, powered by a high-performance Rust parser integrated via NIFs
  """

  def project do
    [
      app: :igniter_js,
      version: @version,
      elixir: "~> 1.17",
      package: package(),
      aliases: aliases(),
      elixirc_paths: elixirc_paths(Mix.env()),
      start_permanent: Mix.env() == :prod,
      docs: docs(),
      deps: deps(),
      description: @description,
      package: package(),
      source_url: @source_url,
      homepage_url: @source_url
    ]
  end

  defp package() do
    [
      files: ~w[
          lib
          native/igniter_js/src
          native/igniter_js/Cargo.*
          native/igniter_js/README.md
          native/igniter_js/.cargo
          checksum-*.exs
          .formatter.exs
          mix.exs
          README*
        ],
      maintainers: [
        "Zach Daniel <zach@zachdaniel.dev>",
        "Shahryar Tavakkoli <shahryar.tbiz@gmail.com>"
      ],
      licenses: ["MIT"],
      links: %{
        "GitHub" => @source_url,
        "Changelog" => "#{@source_url}/blob/main/CHANGELOG.md",
        "Discord" => "https://discord.gg/HTHRaaVPUc",
        "Website" => "https://ash-hq.org",
        "Forum" => "https://elixirforum.com/c/ash-framework-forum/",
        "REUSE Compliance" => "https://api.reuse.software/info/github.com/ash-project/igniter_js"
      }
    ]
  end

  defp elixirc_paths(:test), do: ["lib", "test/support"]
  defp elixirc_paths(_), do: ["lib"]

  defp docs do
    [
      main: "readme",
      source_ref: "v#{@version}",
      logo: "logos/igniter-logo.png",
      extra_section: "GUIDES",
      before_closing_head_tag: fn type ->
        if type == :html do
          """
          <script>
            if (location.hostname === "hexdocs.pm") {
              var script = document.createElement("script");
              script.src = "https://plausible.io/js/script.js";
              script.setAttribute("defer", "defer")
              script.setAttribute("data-domain", "ashhexdocs")
              document.head.appendChild(script);
            }
          </script>
          """
        end
      end,
      extras: [
        {"README.md", title: "Home"},
        "CHANGELOG.md"
      ],
      groups_for_extras: [
        Tutorials: ~r'documentation/tutorials',
        "How To": ~r'documentation/how_to',
        Topics: ~r'documentation/topics',
        DSLs: ~r'documentation/dsls',
        "About IgniterJs": [
          "CHANGELOG.md"
        ]
      ]
      # groups_for_modules: [
      # ]
    ]
  end

  # Run "mix help compile.app" to learn about applications.
  def application do
    [
      extra_applications: [:logger],
      mod: {IgniterJs.Application, []}
    ]
  end

  # Run "mix help deps" to learn about dependencies.
  defp deps do
    [
      {:rustler, "~> 0.38.0", optional: true},
      {:jason, "~> 1.4 and >= 1.4.5"},
      {:rustler_precompiled, "~> 0.10 and >= 0.10.1"},
      {:ex_doc, "~> 0.40 and >= 0.40.5", only: [:dev, :test], runtime: false},
      {:ex_check, "~> 0.17 and >= 0.17.1", only: [:dev, :test]},
      {:credo, ">= 1.7.19", only: [:dev, :test], runtime: false},
      {:dialyxir, ">= 1.4.9", only: [:dev, :test], runtime: false},
      {:sobelow, ">= 0.20.0", only: [:dev, :test], runtime: false},
      {:git_ops, "~> 2.13 and >= 2.13.0", only: [:dev, :test]},
      {:mix_audit, ">= 2.1.5", only: [:dev, :test], runtime: false}
    ]
  end

  defp aliases do
    [
      sobelow: "sobelow --skip",
      credo: "credo --strict"
    ]
  end
end
