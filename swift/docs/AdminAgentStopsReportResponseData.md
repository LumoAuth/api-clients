# AdminAgentStopsReportResponseData

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stop** | **AnyCodable** |  | [optional] 
**ended** | **AnyCodable** | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. | [optional] 
**enforcementPoints** | [AdminAgentStopsReportResponseDataEnforcementPointsItem] |  | [optional] 
**worstCase** | [**AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md) |  | [optional] 
**admittedAfterStop** | **[AnyCodable]** |  | [optional] 
**reportedAfterStop** | **[AnyCodable]** |  | [optional] 
**refusedAfterStop** | [AdminAgentStopsReportResponseDataRefusedAfterStopItem] | Refusals at an enforcement point after the stop, from the audit entries &#x60;mcp.token.refused&#x60; and &#x60;mcp.request.refused&#x60;. An entry with &#x60;names_agent: false&#x60; is a count that an MCP server reported without naming the caller. | [optional] 
**recordsWaiting** | **Int** | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. | [optional] 
**generatedAt** | **Date** |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


