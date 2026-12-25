# AdminAgentStopsReportResponseDataRefusedAfterStopItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Time** | Pointer to **time.Time** |  | [optional] 
**Event** | Pointer to **string** |  | [optional] 
**McpServer** | Pointer to **string** |  | [optional] 
**ServerName** | Pointer to **NullableString** |  | [optional] 
**Reason** | Pointer to **NullableString** |  | [optional] 
**Tool** | Pointer to **NullableString** |  | [optional] 
**Count** | Pointer to **int32** |  | [optional] 
**NamesAgent** | Pointer to **bool** |  | [optional] 
**AuditId** | Pointer to **NullableInt32** |  | [optional] 

## Methods

### NewAdminAgentStopsReportResponseDataRefusedAfterStopItem

`func NewAdminAgentStopsReportResponseDataRefusedAfterStopItem() *AdminAgentStopsReportResponseDataRefusedAfterStopItem`

NewAdminAgentStopsReportResponseDataRefusedAfterStopItem instantiates a new AdminAgentStopsReportResponseDataRefusedAfterStopItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsReportResponseDataRefusedAfterStopItemWithDefaults

`func NewAdminAgentStopsReportResponseDataRefusedAfterStopItemWithDefaults() *AdminAgentStopsReportResponseDataRefusedAfterStopItem`

NewAdminAgentStopsReportResponseDataRefusedAfterStopItemWithDefaults instantiates a new AdminAgentStopsReportResponseDataRefusedAfterStopItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetTime

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetTime() time.Time`

GetTime returns the Time field if non-nil, zero value otherwise.

### GetTimeOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetTimeOk() (*time.Time, bool)`

GetTimeOk returns a tuple with the Time field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTime

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetTime(v time.Time)`

SetTime sets Time field to given value.

### HasTime

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasTime() bool`

HasTime returns a boolean if a field has been set.

### GetEvent

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetEvent() string`

GetEvent returns the Event field if non-nil, zero value otherwise.

### GetEventOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetEventOk() (*string, bool)`

GetEventOk returns a tuple with the Event field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEvent

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetEvent(v string)`

SetEvent sets Event field to given value.

### HasEvent

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasEvent() bool`

HasEvent returns a boolean if a field has been set.

### GetMcpServer

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetMcpServer() string`

GetMcpServer returns the McpServer field if non-nil, zero value otherwise.

### GetMcpServerOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetMcpServerOk() (*string, bool)`

GetMcpServerOk returns a tuple with the McpServer field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMcpServer

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetMcpServer(v string)`

SetMcpServer sets McpServer field to given value.

### HasMcpServer

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasMcpServer() bool`

HasMcpServer returns a boolean if a field has been set.

### GetServerName

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetServerName() string`

GetServerName returns the ServerName field if non-nil, zero value otherwise.

### GetServerNameOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetServerNameOk() (*string, bool)`

GetServerNameOk returns a tuple with the ServerName field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerName

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetServerName(v string)`

SetServerName sets ServerName field to given value.

### HasServerName

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasServerName() bool`

HasServerName returns a boolean if a field has been set.

### SetServerNameNil

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetServerNameNil(b bool)`

 SetServerNameNil sets the value for ServerName to be an explicit nil

### UnsetServerName
`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) UnsetServerName()`

UnsetServerName ensures that no value is present for ServerName, not even an explicit nil
### GetReason

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetReason() string`

GetReason returns the Reason field if non-nil, zero value otherwise.

### GetReasonOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetReasonOk() (*string, bool)`

GetReasonOk returns a tuple with the Reason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReason

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetReason(v string)`

SetReason sets Reason field to given value.

### HasReason

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasReason() bool`

HasReason returns a boolean if a field has been set.

### SetReasonNil

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetReasonNil(b bool)`

 SetReasonNil sets the value for Reason to be an explicit nil

### UnsetReason
`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) UnsetReason()`

UnsetReason ensures that no value is present for Reason, not even an explicit nil
### GetTool

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetTool() string`

GetTool returns the Tool field if non-nil, zero value otherwise.

### GetToolOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetToolOk() (*string, bool)`

GetToolOk returns a tuple with the Tool field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTool

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetTool(v string)`

SetTool sets Tool field to given value.

### HasTool

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasTool() bool`

HasTool returns a boolean if a field has been set.

### SetToolNil

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetToolNil(b bool)`

 SetToolNil sets the value for Tool to be an explicit nil

### UnsetTool
`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) UnsetTool()`

UnsetTool ensures that no value is present for Tool, not even an explicit nil
### GetCount

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetCount() int32`

GetCount returns the Count field if non-nil, zero value otherwise.

### GetCountOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetCountOk() (*int32, bool)`

GetCountOk returns a tuple with the Count field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCount

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetCount(v int32)`

SetCount sets Count field to given value.

### HasCount

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasCount() bool`

HasCount returns a boolean if a field has been set.

### GetNamesAgent

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetNamesAgent() bool`

GetNamesAgent returns the NamesAgent field if non-nil, zero value otherwise.

### GetNamesAgentOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetNamesAgentOk() (*bool, bool)`

GetNamesAgentOk returns a tuple with the NamesAgent field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetNamesAgent

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetNamesAgent(v bool)`

SetNamesAgent sets NamesAgent field to given value.

### HasNamesAgent

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasNamesAgent() bool`

HasNamesAgent returns a boolean if a field has been set.

### GetAuditId

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetAuditId() int32`

GetAuditId returns the AuditId field if non-nil, zero value otherwise.

### GetAuditIdOk

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) GetAuditIdOk() (*int32, bool)`

GetAuditIdOk returns a tuple with the AuditId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuditId

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetAuditId(v int32)`

SetAuditId sets AuditId field to given value.

### HasAuditId

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) HasAuditId() bool`

HasAuditId returns a boolean if a field has been set.

### SetAuditIdNil

`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) SetAuditIdNil(b bool)`

 SetAuditIdNil sets the value for AuditId to be an explicit nil

### UnsetAuditId
`func (o *AdminAgentStopsReportResponseDataRefusedAfterStopItem) UnsetAuditId()`

UnsetAuditId ensures that no value is present for AuditId, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


