Feature: README factory progress refresh
  Scenario: README refresh uses ordinary project tasks
    Given README.md with a factory-progress marker pair
    When the progress block is refreshed through an ordinary project task
    Then README.md holds exactly one factory-progress block between its markers
    And only the progress block in README.md changes
    And no direct development-branch push occurs
    And the test runs under one minute with no whole-board or logfile reads
    And the Petri net is unchanged
