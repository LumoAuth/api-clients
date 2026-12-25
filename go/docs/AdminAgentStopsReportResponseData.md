# AdminAgentStopsReportResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Stop** | Pointer to **map[string]interface{}** |  | [optional] 
**Ended** | Pointer to **map[string]interface{}** | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. | [optional] 
**EnforcementPoints** | Pointer to [**[]AdminAgentStopsReportResponseDataEnforcementPointsItem**](AdminAgentStopsReportResponseDataEnforcementPointsItem.md) |  | [optional] 
**WorstCase** | Pointer to [**AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md) |  | [optional] 
**AdmittedAfterStop** | Pointer to **[]map[string]interface{}** |  | [optional] 
**ReportedAfterStop** | Pointer to **[]map[string]interface{}** |  | [optional] 
**RefusedAfterStop** | Pointer to [**[]AdminAgentStopsReportResponseDataRefusedAfterStopItem**](AdminAgentStopsReportResponseDataRefusedAfterStopItem.md) | Refusals at an enforcement point after the stop, from the audit entries &#x60;mcp.token.refused&#x60; and &#x60;mcp.request.refused&#x60;. An entry with &#x60;names_agent: false&#x60; is a count that an MCP server reported without naming the caller. | [optional] 
**RecordsWaiting** | Pointer to **int32** | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. | [optional] 
**GeneratedAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewAdminAgentStopsReportResponseData

`func NewAdminAgentStopsReportResponseData() *AdminAgentStopsReportResponseData`

NewAdminAgentStopsReportResponseData instantiates a new AdminAgentStopsReportResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsReportResponseDataWithDefaults

`func NewAdminAgentStopsReportResponseDataWithDefaults() *AdminAgentStopsReportResponseData`

NewAdminAgentStopsReportResponseDataWithDefaults instantiates a new AdminAgentStopsReportResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetStop

`func (o *AdminAgentStopsReportResponseData) GetStop() map[string]interface{}`

GetStop returns the Stop field if non-nil, zero value otherwise.

### GetStopOk

`func (o *AdminAgentStopsReportResponseData) GetStopOk() (*map[string]interface{}, bool)`

GetStopOk returns a tuple with the Stop field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStop

`func (o *AdminAgentStopsReportResponseData) SetStop(v map[string]interface{})`

SetStop sets Stop field to given value.

### HasStop

`func (o *AdminAgentStopsReportResponseData) HasStop() bool`

HasStop returns a boolean if a field has been set.

### GetEnded

`func (o *AdminAgentStopsReportResponseData) GetEnded() map[string]interface{}`

GetEnded returns the Ended field if non-nil, zero value otherwise.

### GetEndedOk

`func (o *AdminAgentStopsReportResponseData) GetEndedOk() (*map[string]interface{}, bool)`

GetEndedOk returns a tuple with the Ended field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnded

`func (o *AdminAgentStopsReportResponseData) SetEnded(v map[string]interface{})`

SetEnded sets Ended field to given value.

### HasEnded

`func (o *AdminAgentStopsReportResponseData) HasEnded() bool`

HasEnded returns a boolean if a field has been set.

### GetEnforcementPoints

`func (o *AdminAgentStopsReportResponseData) GetEnforcementPoints() []AdminAgentStopsReportResponseDataEnforcementPointsItem`

GetEnforcementPoints returns the EnforcementPoints field if non-nil, zero value otherwise.

### GetEnforcementPointsOk

`func (o *AdminAgentStopsReportResponseData) GetEnforcementPointsOk() (*[]AdminAgentStopsReportResponseDataEnforcementPointsItem, bool)`

GetEnforcementPointsOk returns a tuple with the EnforcementPoints field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnforcementPoints

`func (o *AdminAgentStopsReportResponseData) SetEnforcementPoints(v []AdminAgentStopsReportResponseDataEnforcementPointsItem)`

SetEnforcementPoints sets EnforcementPoints field to given value.

### HasEnforcementPoints

`func (o *AdminAgentStopsReportResponseData) HasEnforcementPoints() bool`

HasEnforcementPoints returns a boolean if a field has been set.

### GetWorstCase

`func (o *AdminAgentStopsReportResponseData) GetWorstCase() AdminAgentStopsReportResponseDataWorstCase`

GetWorstCase returns the WorstCase field if non-nil, zero value otherwise.

### GetWorstCaseOk

`func (o *AdminAgentStopsReportResponseData) GetWorstCaseOk() (*AdminAgentStopsReportResponseDataWorstCase, bool)`

GetWorstCaseOk returns a tuple with the WorstCase field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWorstCase

`func (o *AdminAgentStopsReportResponseData) SetWorstCase(v AdminAgentStopsReportResponseDataWorstCase)`

SetWorstCase sets WorstCase field to given value.

### HasWorstCase

`func (o *AdminAgentStopsReportResponseData) HasWorstCase() bool`

HasWorstCase returns a boolean if a field has been set.

### GetAdmittedAfterStop

`func (o *AdminAgentStopsReportResponseData) GetAdmittedAfterStop() []map[string]interface{}`

GetAdmittedAfterStop returns the AdmittedAfterStop field if non-nil, zero value otherwise.

### GetAdmittedAfterStopOk

`func (o *AdminAgentStopsReportResponseData) GetAdmittedAfterStopOk() (*[]map[string]interface{}, bool)`

GetAdmittedAfterStopOk returns a tuple with the AdmittedAfterStop field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAdmittedAfterStop

`func (o *AdminAgentStopsReportResponseData) SetAdmittedAfterStop(v []map[string]interface{})`

SetAdmittedAfterStop sets AdmittedAfterStop field to given value.

### HasAdmittedAfterStop

`func (o *AdminAgentStopsReportResponseData) HasAdmittedAfterStop() bool`

HasAdmittedAfterStop returns a boolean if a field has been set.

### GetReportedAfterStop

`func (o *AdminAgentStopsReportResponseData) GetReportedAfterStop() []map[string]interface{}`

GetReportedAfterStop returns the ReportedAfterStop field if non-nil, zero value otherwise.

### GetReportedAfterStopOk

`func (o *AdminAgentStopsReportResponseData) GetReportedAfterStopOk() (*[]map[string]interface{}, bool)`

GetReportedAfterStopOk returns a tuple with the ReportedAfterStop field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReportedAfterStop

`func (o *AdminAgentStopsReportResponseData) SetReportedAfterStop(v []map[string]interface{})`

SetReportedAfterStop sets ReportedAfterStop field to given value.

### HasReportedAfterStop

`func (o *AdminAgentStopsReportResponseData) HasReportedAfterStop() bool`

HasReportedAfterStop returns a boolean if a field has been set.

### GetRefusedAfterStop

`func (o *AdminAgentStopsReportResponseData) GetRefusedAfterStop() []AdminAgentStopsReportResponseDataRefusedAfterStopItem`

GetRefusedAfterStop returns the RefusedAfterStop field if non-nil, zero value otherwise.

### GetRefusedAfterStopOk

`func (o *AdminAgentStopsReportResponseData) GetRefusedAfterStopOk() (*[]AdminAgentStopsReportResponseDataRefusedAfterStopItem, bool)`

GetRefusedAfterStopOk returns a tuple with the RefusedAfterStop field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRefusedAfterStop

`func (o *AdminAgentStopsReportResponseData) SetRefusedAfterStop(v []AdminAgentStopsReportResponseDataRefusedAfterStopItem)`

SetRefusedAfterStop sets RefusedAfterStop field to given value.

### HasRefusedAfterStop

`func (o *AdminAgentStopsReportResponseData) HasRefusedAfterStop() bool`

HasRefusedAfterStop returns a boolean if a field has been set.

### GetRecordsWaiting

`func (o *AdminAgentStopsReportResponseData) GetRecordsWaiting() int32`

GetRecordsWaiting returns the RecordsWaiting field if non-nil, zero value otherwise.

### GetRecordsWaitingOk

`func (o *AdminAgentStopsReportResponseData) GetRecordsWaitingOk() (*int32, bool)`

GetRecordsWaitingOk returns a tuple with the RecordsWaiting field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecordsWaiting

`func (o *AdminAgentStopsReportResponseData) SetRecordsWaiting(v int32)`

SetRecordsWaiting sets RecordsWaiting field to given value.

### HasRecordsWaiting

`func (o *AdminAgentStopsReportResponseData) HasRecordsWaiting() bool`

HasRecordsWaiting returns a boolean if a field has been set.

### GetGeneratedAt

`func (o *AdminAgentStopsReportResponseData) GetGeneratedAt() time.Time`

GetGeneratedAt returns the GeneratedAt field if non-nil, zero value otherwise.

### GetGeneratedAtOk

`func (o *AdminAgentStopsReportResponseData) GetGeneratedAtOk() (*time.Time, bool)`

GetGeneratedAtOk returns a tuple with the GeneratedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGeneratedAt

`func (o *AdminAgentStopsReportResponseData) SetGeneratedAt(v time.Time)`

SetGeneratedAt sets GeneratedAt field to given value.

### HasGeneratedAt

`func (o *AdminAgentStopsReportResponseData) HasGeneratedAt() bool`

HasGeneratedAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


