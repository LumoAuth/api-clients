# McpServerRuntimeTokenStatusResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Active** | Pointer to **bool** |  | [optional] 
**Exp** | Pointer to **int32** | Expiry of the token (Unix time), when active. | [optional] 
**Reason** | Pointer to **string** | Why the token is not active. | [optional] 

## Methods

### NewMcpServerRuntimeTokenStatusResponse

`func NewMcpServerRuntimeTokenStatusResponse() *McpServerRuntimeTokenStatusResponse`

NewMcpServerRuntimeTokenStatusResponse instantiates a new McpServerRuntimeTokenStatusResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeTokenStatusResponseWithDefaults

`func NewMcpServerRuntimeTokenStatusResponseWithDefaults() *McpServerRuntimeTokenStatusResponse`

NewMcpServerRuntimeTokenStatusResponseWithDefaults instantiates a new McpServerRuntimeTokenStatusResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetActive

`func (o *McpServerRuntimeTokenStatusResponse) GetActive() bool`

GetActive returns the Active field if non-nil, zero value otherwise.

### GetActiveOk

`func (o *McpServerRuntimeTokenStatusResponse) GetActiveOk() (*bool, bool)`

GetActiveOk returns a tuple with the Active field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActive

`func (o *McpServerRuntimeTokenStatusResponse) SetActive(v bool)`

SetActive sets Active field to given value.

### HasActive

`func (o *McpServerRuntimeTokenStatusResponse) HasActive() bool`

HasActive returns a boolean if a field has been set.

### GetExp

`func (o *McpServerRuntimeTokenStatusResponse) GetExp() int32`

GetExp returns the Exp field if non-nil, zero value otherwise.

### GetExpOk

`func (o *McpServerRuntimeTokenStatusResponse) GetExpOk() (*int32, bool)`

GetExpOk returns a tuple with the Exp field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExp

`func (o *McpServerRuntimeTokenStatusResponse) SetExp(v int32)`

SetExp sets Exp field to given value.

### HasExp

`func (o *McpServerRuntimeTokenStatusResponse) HasExp() bool`

HasExp returns a boolean if a field has been set.

### GetReason

`func (o *McpServerRuntimeTokenStatusResponse) GetReason() string`

GetReason returns the Reason field if non-nil, zero value otherwise.

### GetReasonOk

`func (o *McpServerRuntimeTokenStatusResponse) GetReasonOk() (*string, bool)`

GetReasonOk returns a tuple with the Reason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReason

`func (o *McpServerRuntimeTokenStatusResponse) SetReason(v string)`

SetReason sets Reason field to given value.

### HasReason

`func (o *McpServerRuntimeTokenStatusResponse) HasReason() bool`

HasReason returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


