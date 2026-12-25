# AdminMcpServersToolsApproveRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Tools** | Pointer to [**[]AdminMcpServersToolsApproveRequestToolsItem**](AdminMcpServersToolsApproveRequestToolsItem.md) |  | [optional] 
**All** | Pointer to **bool** | Approve every waiting definition. Needs &#x60;waiting_version&#x60;. Use &#x60;tools&#x60; or &#x60;all&#x60;, not both. | [optional] 
**WaitingVersion** | Pointer to **string** | With &#x60;all&#x60;: the &#x60;waiting_version&#x60; of the tool list that was reviewed. | [optional] 

## Methods

### NewAdminMcpServersToolsApproveRequest

`func NewAdminMcpServersToolsApproveRequest() *AdminMcpServersToolsApproveRequest`

NewAdminMcpServersToolsApproveRequest instantiates a new AdminMcpServersToolsApproveRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersToolsApproveRequestWithDefaults

`func NewAdminMcpServersToolsApproveRequestWithDefaults() *AdminMcpServersToolsApproveRequest`

NewAdminMcpServersToolsApproveRequestWithDefaults instantiates a new AdminMcpServersToolsApproveRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetTools

`func (o *AdminMcpServersToolsApproveRequest) GetTools() []AdminMcpServersToolsApproveRequestToolsItem`

GetTools returns the Tools field if non-nil, zero value otherwise.

### GetToolsOk

`func (o *AdminMcpServersToolsApproveRequest) GetToolsOk() (*[]AdminMcpServersToolsApproveRequestToolsItem, bool)`

GetToolsOk returns a tuple with the Tools field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTools

`func (o *AdminMcpServersToolsApproveRequest) SetTools(v []AdminMcpServersToolsApproveRequestToolsItem)`

SetTools sets Tools field to given value.

### HasTools

`func (o *AdminMcpServersToolsApproveRequest) HasTools() bool`

HasTools returns a boolean if a field has been set.

### GetAll

`func (o *AdminMcpServersToolsApproveRequest) GetAll() bool`

GetAll returns the All field if non-nil, zero value otherwise.

### GetAllOk

`func (o *AdminMcpServersToolsApproveRequest) GetAllOk() (*bool, bool)`

GetAllOk returns a tuple with the All field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAll

`func (o *AdminMcpServersToolsApproveRequest) SetAll(v bool)`

SetAll sets All field to given value.

### HasAll

`func (o *AdminMcpServersToolsApproveRequest) HasAll() bool`

HasAll returns a boolean if a field has been set.

### GetWaitingVersion

`func (o *AdminMcpServersToolsApproveRequest) GetWaitingVersion() string`

GetWaitingVersion returns the WaitingVersion field if non-nil, zero value otherwise.

### GetWaitingVersionOk

`func (o *AdminMcpServersToolsApproveRequest) GetWaitingVersionOk() (*string, bool)`

GetWaitingVersionOk returns a tuple with the WaitingVersion field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWaitingVersion

`func (o *AdminMcpServersToolsApproveRequest) SetWaitingVersion(v string)`

SetWaitingVersion sets WaitingVersion field to given value.

### HasWaitingVersion

`func (o *AdminMcpServersToolsApproveRequest) HasWaitingVersion() bool`

HasWaitingVersion returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


