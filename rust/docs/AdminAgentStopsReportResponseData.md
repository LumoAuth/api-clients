# AdminAgentStopsReportResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stop** | Option<[**serde_json::Value**](.md)> |  | [optional]
**ended** | Option<[**serde_json::Value**](.md)> | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. | [optional]
**enforcement_points** | Option<[**Vec<models::AdminAgentStopsReportResponseDataEnforcementPointsItem>**](AdminAgentStopsReportResponseDataEnforcementPointsItem.md)> |  | [optional]
**worst_case** | Option<[**models::AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md)> |  | [optional]
**admitted_after_stop** | Option<[**Vec<serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**reported_after_stop** | Option<[**Vec<serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**refused_after_stop** | Option<[**Vec<models::AdminAgentStopsReportResponseDataRefusedAfterStopItem>**](AdminAgentStopsReportResponseDataRefusedAfterStopItem.md)> | Refusals at an enforcement point after the stop, from the audit entries `mcp.token.refused` and `mcp.request.refused`. An entry with `names_agent: false` is a count that an MCP server reported without naming the caller. | [optional]
**records_waiting** | Option<**i32**> | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. | [optional]
**generated_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


