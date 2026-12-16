# EnableClientResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Message** | Pointer to **string** |  | [optional] 
**Data** | Pointer to [**OAuthClient**](OAuthClient.md) |  | [optional] 

## Methods

### NewEnableClientResponse

`func NewEnableClientResponse() *EnableClientResponse`

NewEnableClientResponse instantiates a new EnableClientResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewEnableClientResponseWithDefaults

`func NewEnableClientResponseWithDefaults() *EnableClientResponse`

NewEnableClientResponseWithDefaults instantiates a new EnableClientResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetMessage

`func (o *EnableClientResponse) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *EnableClientResponse) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *EnableClientResponse) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *EnableClientResponse) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### GetData

`func (o *EnableClientResponse) GetData() OAuthClient`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *EnableClientResponse) GetDataOk() (*OAuthClient, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *EnableClientResponse) SetData(v OAuthClient)`

SetData sets Data field to given value.

### HasData

`func (o *EnableClientResponse) HasData() bool`

HasData returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


