# AdminMcpServersToolsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]AdminMcpServersToolsListResponseDataItem**](AdminMcpServersToolsListResponseDataItem.md) |  | [optional] 
**ServerId** | Pointer to **string** |  | [optional] 
**PinningMode** | Pointer to **string** |  | [optional] 
**Kinds** | Pointer to [**[]AdminMcpServersToolsListResponseKindsItem**](AdminMcpServersToolsListResponseKindsItem.md) | The six kinds in the order of the LumoAuth Guard, with its label and sentence for each, word for word. | [optional] 
**BaselineAt** | Pointer to **NullableTime** |  | [optional] 
**HashForm** | Pointer to **string** |  | [optional] 

## Methods

### NewAdminMcpServersToolsListResponse

`func NewAdminMcpServersToolsListResponse() *AdminMcpServersToolsListResponse`

NewAdminMcpServersToolsListResponse instantiates a new AdminMcpServersToolsListResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersToolsListResponseWithDefaults

`func NewAdminMcpServersToolsListResponseWithDefaults() *AdminMcpServersToolsListResponse`

NewAdminMcpServersToolsListResponseWithDefaults instantiates a new AdminMcpServersToolsListResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminMcpServersToolsListResponse) GetData() []AdminMcpServersToolsListResponseDataItem`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminMcpServersToolsListResponse) GetDataOk() (*[]AdminMcpServersToolsListResponseDataItem, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminMcpServersToolsListResponse) SetData(v []AdminMcpServersToolsListResponseDataItem)`

SetData sets Data field to given value.

### HasData

`func (o *AdminMcpServersToolsListResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetServerId

`func (o *AdminMcpServersToolsListResponse) GetServerId() string`

GetServerId returns the ServerId field if non-nil, zero value otherwise.

### GetServerIdOk

`func (o *AdminMcpServersToolsListResponse) GetServerIdOk() (*string, bool)`

GetServerIdOk returns a tuple with the ServerId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerId

`func (o *AdminMcpServersToolsListResponse) SetServerId(v string)`

SetServerId sets ServerId field to given value.

### HasServerId

`func (o *AdminMcpServersToolsListResponse) HasServerId() bool`

HasServerId returns a boolean if a field has been set.

### GetPinningMode

`func (o *AdminMcpServersToolsListResponse) GetPinningMode() string`

GetPinningMode returns the PinningMode field if non-nil, zero value otherwise.

### GetPinningModeOk

`func (o *AdminMcpServersToolsListResponse) GetPinningModeOk() (*string, bool)`

GetPinningModeOk returns a tuple with the PinningMode field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPinningMode

`func (o *AdminMcpServersToolsListResponse) SetPinningMode(v string)`

SetPinningMode sets PinningMode field to given value.

### HasPinningMode

`func (o *AdminMcpServersToolsListResponse) HasPinningMode() bool`

HasPinningMode returns a boolean if a field has been set.

### GetKinds

`func (o *AdminMcpServersToolsListResponse) GetKinds() []AdminMcpServersToolsListResponseKindsItem`

GetKinds returns the Kinds field if non-nil, zero value otherwise.

### GetKindsOk

`func (o *AdminMcpServersToolsListResponse) GetKindsOk() (*[]AdminMcpServersToolsListResponseKindsItem, bool)`

GetKindsOk returns a tuple with the Kinds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKinds

`func (o *AdminMcpServersToolsListResponse) SetKinds(v []AdminMcpServersToolsListResponseKindsItem)`

SetKinds sets Kinds field to given value.

### HasKinds

`func (o *AdminMcpServersToolsListResponse) HasKinds() bool`

HasKinds returns a boolean if a field has been set.

### GetBaselineAt

`func (o *AdminMcpServersToolsListResponse) GetBaselineAt() time.Time`

GetBaselineAt returns the BaselineAt field if non-nil, zero value otherwise.

### GetBaselineAtOk

`func (o *AdminMcpServersToolsListResponse) GetBaselineAtOk() (*time.Time, bool)`

GetBaselineAtOk returns a tuple with the BaselineAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetBaselineAt

`func (o *AdminMcpServersToolsListResponse) SetBaselineAt(v time.Time)`

SetBaselineAt sets BaselineAt field to given value.

### HasBaselineAt

`func (o *AdminMcpServersToolsListResponse) HasBaselineAt() bool`

HasBaselineAt returns a boolean if a field has been set.

### SetBaselineAtNil

`func (o *AdminMcpServersToolsListResponse) SetBaselineAtNil(b bool)`

 SetBaselineAtNil sets the value for BaselineAt to be an explicit nil

### UnsetBaselineAt
`func (o *AdminMcpServersToolsListResponse) UnsetBaselineAt()`

UnsetBaselineAt ensures that no value is present for BaselineAt, not even an explicit nil
### GetHashForm

`func (o *AdminMcpServersToolsListResponse) GetHashForm() string`

GetHashForm returns the HashForm field if non-nil, zero value otherwise.

### GetHashFormOk

`func (o *AdminMcpServersToolsListResponse) GetHashFormOk() (*string, bool)`

GetHashFormOk returns a tuple with the HashForm field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetHashForm

`func (o *AdminMcpServersToolsListResponse) SetHashForm(v string)`

SetHashForm sets HashForm field to given value.

### HasHashForm

`func (o *AdminMcpServersToolsListResponse) HasHashForm() bool`

HasHashForm returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


