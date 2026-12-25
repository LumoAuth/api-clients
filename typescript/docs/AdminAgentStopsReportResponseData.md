# AdminAgentStopsReportResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stop** | **object** |  | [optional] [default to undefined]
**ended** | **object** | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. | [optional] [default to undefined]
**enforcement_points** | [**Array&lt;AdminAgentStopsReportResponseDataEnforcementPointsItem&gt;**](AdminAgentStopsReportResponseDataEnforcementPointsItem.md) |  | [optional] [default to undefined]
**worst_case** | [**AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md) |  | [optional] [default to undefined]
**admitted_after_stop** | **Array&lt;object&gt;** |  | [optional] [default to undefined]
**reported_after_stop** | **Array&lt;object&gt;** |  | [optional] [default to undefined]
**refused_after_stop** | [**Array&lt;AdminAgentStopsReportResponseDataRefusedAfterStopItem&gt;**](AdminAgentStopsReportResponseDataRefusedAfterStopItem.md) | Refusals at an enforcement point after the stop, from the audit entries &#x60;mcp.token.refused&#x60; and &#x60;mcp.request.refused&#x60;. An entry with &#x60;names_agent: false&#x60; is a count that an MCP server reported without naming the caller. | [optional] [default to undefined]
**records_waiting** | **number** | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. | [optional] [default to undefined]
**generated_at** | **string** |  | [optional] [default to undefined]

## Example

```typescript
import { AdminAgentStopsReportResponseData } from '@lumoauth/api-client';

const instance: AdminAgentStopsReportResponseData = {
    stop,
    ended,
    enforcement_points,
    worst_case,
    admitted_after_stop,
    reported_after_stop,
    refused_after_stop,
    records_waiting,
    generated_at,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
