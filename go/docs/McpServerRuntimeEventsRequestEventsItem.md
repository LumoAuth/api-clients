# McpServerRuntimeEventsRequestEventsItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | **string** |  | 
**Reason** | Pointer to **string** | &#x60;request_refused&#x60; only. | [optional] 
**Tool** | Pointer to **string** |  | [optional] 
**Count** | Pointer to **int32** | &#x60;request_refused&#x60; only. | [optional] 
**ActionId** | Pointer to **string** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. | [optional] 
**Outcome** | Pointer to **string** | &#x60;tool_outcome&#x60; only. | [optional] 
**DurationMs** | Pointer to **int32** | &#x60;tool_outcome&#x60; only: how long the tool ran. | [optional] 
**ErrorCode** | Pointer to **string** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. | [optional] 

## Methods

### NewMcpServerRuntimeEventsRequestEventsItem

`func NewMcpServerRuntimeEventsRequestEventsItem(type_ string, ) *McpServerRuntimeEventsRequestEventsItem`

NewMcpServerRuntimeEventsRequestEventsItem instantiates a new McpServerRuntimeEventsRequestEventsItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeEventsRequestEventsItemWithDefaults

`func NewMcpServerRuntimeEventsRequestEventsItemWithDefaults() *McpServerRuntimeEventsRequestEventsItem`

NewMcpServerRuntimeEventsRequestEventsItemWithDefaults instantiates a new McpServerRuntimeEventsRequestEventsItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetType

`func (o *McpServerRuntimeEventsRequestEventsItem) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *McpServerRuntimeEventsRequestEventsItem) SetType(v string)`

SetType sets Type field to given value.


### GetReason

`func (o *McpServerRuntimeEventsRequestEventsItem) GetReason() string`

GetReason returns the Reason field if non-nil, zero value otherwise.

### GetReasonOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetReasonOk() (*string, bool)`

GetReasonOk returns a tuple with the Reason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReason

`func (o *McpServerRuntimeEventsRequestEventsItem) SetReason(v string)`

SetReason sets Reason field to given value.

### HasReason

`func (o *McpServerRuntimeEventsRequestEventsItem) HasReason() bool`

HasReason returns a boolean if a field has been set.

### GetTool

`func (o *McpServerRuntimeEventsRequestEventsItem) GetTool() string`

GetTool returns the Tool field if non-nil, zero value otherwise.

### GetToolOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetToolOk() (*string, bool)`

GetToolOk returns a tuple with the Tool field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTool

`func (o *McpServerRuntimeEventsRequestEventsItem) SetTool(v string)`

SetTool sets Tool field to given value.

### HasTool

`func (o *McpServerRuntimeEventsRequestEventsItem) HasTool() bool`

HasTool returns a boolean if a field has been set.

### GetCount

`func (o *McpServerRuntimeEventsRequestEventsItem) GetCount() int32`

GetCount returns the Count field if non-nil, zero value otherwise.

### GetCountOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetCountOk() (*int32, bool)`

GetCountOk returns a tuple with the Count field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCount

`func (o *McpServerRuntimeEventsRequestEventsItem) SetCount(v int32)`

SetCount sets Count field to given value.

### HasCount

`func (o *McpServerRuntimeEventsRequestEventsItem) HasCount() bool`

HasCount returns a boolean if a field has been set.

### GetActionId

`func (o *McpServerRuntimeEventsRequestEventsItem) GetActionId() string`

GetActionId returns the ActionId field if non-nil, zero value otherwise.

### GetActionIdOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetActionIdOk() (*string, bool)`

GetActionIdOk returns a tuple with the ActionId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActionId

`func (o *McpServerRuntimeEventsRequestEventsItem) SetActionId(v string)`

SetActionId sets ActionId field to given value.

### HasActionId

`func (o *McpServerRuntimeEventsRequestEventsItem) HasActionId() bool`

HasActionId returns a boolean if a field has been set.

### GetOutcome

`func (o *McpServerRuntimeEventsRequestEventsItem) GetOutcome() string`

GetOutcome returns the Outcome field if non-nil, zero value otherwise.

### GetOutcomeOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetOutcomeOk() (*string, bool)`

GetOutcomeOk returns a tuple with the Outcome field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOutcome

`func (o *McpServerRuntimeEventsRequestEventsItem) SetOutcome(v string)`

SetOutcome sets Outcome field to given value.

### HasOutcome

`func (o *McpServerRuntimeEventsRequestEventsItem) HasOutcome() bool`

HasOutcome returns a boolean if a field has been set.

### GetDurationMs

`func (o *McpServerRuntimeEventsRequestEventsItem) GetDurationMs() int32`

GetDurationMs returns the DurationMs field if non-nil, zero value otherwise.

### GetDurationMsOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetDurationMsOk() (*int32, bool)`

GetDurationMsOk returns a tuple with the DurationMs field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDurationMs

`func (o *McpServerRuntimeEventsRequestEventsItem) SetDurationMs(v int32)`

SetDurationMs sets DurationMs field to given value.

### HasDurationMs

`func (o *McpServerRuntimeEventsRequestEventsItem) HasDurationMs() bool`

HasDurationMs returns a boolean if a field has been set.

### GetErrorCode

`func (o *McpServerRuntimeEventsRequestEventsItem) GetErrorCode() string`

GetErrorCode returns the ErrorCode field if non-nil, zero value otherwise.

### GetErrorCodeOk

`func (o *McpServerRuntimeEventsRequestEventsItem) GetErrorCodeOk() (*string, bool)`

GetErrorCodeOk returns a tuple with the ErrorCode field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetErrorCode

`func (o *McpServerRuntimeEventsRequestEventsItem) SetErrorCode(v string)`

SetErrorCode sets ErrorCode field to given value.

### HasErrorCode

`func (o *McpServerRuntimeEventsRequestEventsItem) HasErrorCode() bool`

HasErrorCode returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


