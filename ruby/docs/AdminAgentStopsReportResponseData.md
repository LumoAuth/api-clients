# LumoAuthApiClient::AdminAgentStopsReportResponseData

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **stop** | **Object** |  | [optional] |
| **ended** | **Object** | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. | [optional] |
| **enforcement_points** | [**Array&lt;AdminAgentStopsReportResponseDataEnforcementPointsItem&gt;**](AdminAgentStopsReportResponseDataEnforcementPointsItem.md) |  | [optional] |
| **worst_case** | [**AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md) |  | [optional] |
| **admitted_after_stop** | **Array&lt;Object&gt;** |  | [optional] |
| **reported_after_stop** | **Array&lt;Object&gt;** |  | [optional] |
| **refused_after_stop** | [**Array&lt;AdminAgentStopsReportResponseDataRefusedAfterStopItem&gt;**](AdminAgentStopsReportResponseDataRefusedAfterStopItem.md) | Refusals at an enforcement point after the stop, from the audit entries &#x60;mcp.token.refused&#x60; and &#x60;mcp.request.refused&#x60;. An entry with &#x60;names_agent: false&#x60; is a count that an MCP server reported without naming the caller. | [optional] |
| **records_waiting** | **Integer** | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. | [optional] |
| **generated_at** | **Time** |  | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::AdminAgentStopsReportResponseData.new(
  stop: null,
  ended: null,
  enforcement_points: null,
  worst_case: null,
  admitted_after_stop: null,
  reported_after_stop: null,
  refused_after_stop: null,
  records_waiting: null,
  generated_at: null
)
```

